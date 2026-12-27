#!/usr/bin/env node
/**
 * # Script/Test/lanes/browser.mjs: browser/WebView test lane host adapter
 *
 * Runs staged upstream test modules inside the Sky harness
 * (`Element/Sky/Source/Workbench/TestHarness`, staged as `vs/land-test`), with
 * real Mocha in a fresh browser realm per module, and converts each raw host
 * report into the shared `land.test.report.v1` schema through
 * `../lib/external.mjs`.
 *
 * ## Modes
 *
 * - `standalone` (default when `--out` is given): serves the compiled out tree
 *   from a loopback static server (`../lib/browser-server.mjs`) and drives an
 *   installed headless Edge/Chrome/Chromium/Brave over raw CDP
 *   (`../lib/browser-cdp.mjs`, Node's built-in WebSocket). No Tauri app, no
 *   Playwright dependency. `--browser <path>` or `LAND_TEST_BROWSER` selects
 *   the executable; `--stage-harness` copies the Sky harness + `vendor/`
 *   assets into `<out>/vs/land-test/` first (Rest does this in real builds).
 * - `tauri`: connects to a running Mountain DebugREPL over loopback TCP
 *   (`../lib/browser-repl.mjs`), imports the staged bridge
 *   (`/Static/Application/vs/land-test/bridge.js`) into the live workbench and
 *   runs each manifest module through `globalThis.__LAND_TEST__.run(...)`.
 *   This mode never launches Tauri or steals desktop focus. `--port` /
 *   `LAND_REPL_PORT` selects the DebugREPL port (default 5051).
 *
 * ## CLI
 *
 *   node Script/Test/lanes/browser.mjs --mode <standalone|tauri> --out <out/vs>
 *     [--variant <name>] [--module <id>]... [--grep <text>] [--timeout <ms>]
 *     [--run-timeout <ms>] [--include-tests] [--json <path|->] [--reporter spec|none]
 *     [--browser <exe>] [--port <DebugREPL port>] [--bridge-url <url>]
 *     [--harness <dir>] [--stage-harness] [--help]
 *
 * Through the shared CLI: `node Script/Test/run.mjs --lane browser --out ...`
 * calls this lane (mode defaults to `standalone`; set
 * `LAND_TEST_BROWSER_MODE=tauri`, `LAND_REPL_PORT`, `LAND_TEST_BROWSER` for the
 * other mode). The lane only reads the manifest and compiled files; it never
 * writes to the out tree unless `--stage-harness` is passed.
 *
 * ## Selection and eligibility
 *
 * Manifest schema-2 `host.browser` (normalised to `hosts`) and
 * `requirements.nodeBuiltin|electron` decide applicability
 * (`../lib/browser-eligibility.mjs`); ineligible modules are reported
 * `not_applicable` with a reason and are never sent to the browser. Schema-1
 * manifests fall back to layer + upstream browser-runner path rules. A module
 * whose schema-2 `requirements.sinon|sinonTest` needs a vendored asset that is
 * absent from the staged harness is reported `error` before launch.
 *
 * ## Backwards compatibility
 *
 * `runBrowserLane(options)` is synchronous only for the legacy call shape with
 * no `out`/`mode`/`replPort` (old `run.mjs` did not forward `--out`): it
 * returns `{ exitCode: 3, report }` with a "not wired" hint. With `out` (or an
 * explicit mode) it returns `Promise<{ exitCode, report }>`.
 *
 * Exit codes: 0 ok; 1 test/run failure; 2 usage/manifest error; 3 legacy
 * no-`out` call (host adapter not reachable from that invocation).
 */

import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import {
	browserEligibility,
	browserRequirementAssets,
} from "../lib/browser-eligibility.mjs";
import {
	findBrowser,
	launchHeadlessBrowser,
	runModuleInBrowser,
} from "../lib/browser-cdp.mjs";
import {
	ReplClient,
	loadBridge,
	runModuleViaRepl,
} from "../lib/browser-repl.mjs";
import {
	HARNESS_SOURCE,
	missingHarnessFiles,
	stageHarness,
	startStaticServer,
} from "../lib/browser-server.mjs";
import { adaptWorkbenchModuleReport } from "../lib/external.mjs";
import {
	deriveLayer,
	loadManifest,
	ManifestError,
	moduleFilePath,
	normalizeModuleID,
	packageIdentityFor,
	resolveOut,
} from "../lib/manifest.mjs";
import { selectModules } from "../lib/node-lane.mjs";
import {
	createReport,
	describeError,
	finalizeReport,
	makeModuleResult,
	writeReport,
} from "../lib/report.mjs";

export const LANE = "browser";

export const HOST_ADAPTER_WIRED = true;

export const DEFAULT_RUN_TIMEOUT = 60000;

export const DEFAULT_REPL_PORT = 5051;

export const DEFAULT_BRIDGE_URL = "/Static/Application/vs/land-test/bridge.js";

export const WIRING_HINT =
	"browser lane is not wired through this Script/Test/run.mjs invocation: --out was not forwarded, so no manifest can be resolved. " +
	"Invoke the host adapter directly (node Script/Test/lanes/browser.mjs --mode standalone --out <out/vs> ... or --mode tauri --port <DebugREPL port> --out <out/vs>) " +
	"or call runBrowserLane({ out, ... }) from run.mjs. Host reports are adapted through Script/Test/lib/external.mjs (adaptWorkbenchModuleReport).";

const REPO_ROOT = path.resolve(
	fileURLToPath(new URL("../../../", import.meta.url)),
);

class UsageError extends Error {}

/**
 * @param {unknown} value
 * @returns {string}
 */
function toPosix(value) {
	return String(value).replace(/\\/g, "/");
}

/**
 * Validate a Mocha full-title grep pattern. Mocha accepts plain regex text or
 * `/pattern/flags`.
 *
 * @param {unknown} raw
 * @returns {string | null}
 */
export function validateGrep(raw) {
	if (raw === null || raw === undefined) {
		return null;
	}

	const text = String(raw);

	if (text.length === 0) {
		return null;
	}

	const match = /^\/(.*)\/([a-z]*)$/.exec(text);

	try {
		if (match) {
			new RegExp(match[1], match[2]);
		} else {
			new RegExp(text);
		}
	} catch (error) {
		throw new UsageError(
			`invalid --grep ${JSON.stringify(text)}: ${error instanceof Error ? error.message : String(error)}`,
		);
	}

	return text;
}

/**
 * Read raw schema-2 manifest entries (requirements/host flags) by module id.
 *
 * @param {string} manifestPath
 * @returns {Map<string, Record<string, any>>}
 */
function readRawManifestEntries(manifestPath) {
	/** @type {Map<string, Record<string, any>>} */
	const entries = new Map();

	try {
		const parsed = JSON.parse(fs.readFileSync(manifestPath, "utf8"));
		const rawModules =
			parsed?.modules ?? parsed?.testModules ?? parsed?.tests;

		if (!Array.isArray(rawModules)) {
			return entries;
		}

		for (const raw of rawModules) {
			if (!raw || typeof raw !== "object") {
				continue;
			}

			const id = normalizeModuleID(
				raw.module ??
					raw.id ??
					raw.moduleID ??
					raw.path ??
					raw.name ??
					raw.file ??
					raw.spec,
			);

			if (id && !entries.has(id)) {
				entries.set(id, raw);
			}
		}
	} catch {
		// parseManifest already validated the manifest; raw details are additive
	}

	return entries;
}

/**
 * Convert one raw harness report to a shared module entry, mapping the
 * harness's zero-test `passed` result onto the lane states `empty`/`filtered`.
 *
 * @param {Record<string, any>} raw
 * @param {{ module: string, layer?: string, kind?: string }} fallback
 * @param {{ grep?: string | null }} [options]
 */
export function adaptBrowserModuleReport(raw, fallback, options = {}) {
	const grep = options.grep ?? null;
	const entry = adaptWorkbenchModuleReport(raw, fallback);

	if (
		entry.state === "passed" &&
		entry.passed === 0 &&
		entry.pending === 0 &&
		entry.failed === 0
	) {
		if (grep !== null) {
			entry.state = "filtered";
			entry.reason = `grep matched no tests in module (grep: ${grep})`;
		} else {
			entry.state = "empty";
			entry.failures.push({
				message: "module registered no tests",
				title: entry.module,
				type: "empty",
			});
		}
	}

	return entry;
}

/**
 * @param {string} module
 * @param {string} layer
 * @param {unknown} error
 * @param {string} host
 */
function errorRawReport(module, layer, error, host) {
	const described = describeError(error);

	return {
		duration_ms: 0,
		error: described.stack
			? { message: described.message, stack: described.stack }
			: described.message,
		failed: 0,
		failures: [],
		filtered: 0,
		host,
		layer,
		module,
		passed: 0,
		pending: 0,
		schema: 1,
		state: "errored",
	};
}

/**
 * Legacy synchronous result when called without an out tree (old run.mjs did
 * not forward --out). Keeps the exit-3 contract for that call shape.
 *
 * @param {{ variant?: string | null, modules?: string[], grep?: string | null }} options
 */
function legacyResult(options = {}) {
	const { variant = null, modules = [], grep = null } = options;
	const report = createReport({
		lane: LANE,
		nodeVersion: process.version,
		packageIdentity: null,
		selection: {
			grep: grep ?? null,
			modules: modules.length > 0 ? [...modules] : null,
		},
		variant,
	});

	report.errors.push(WIRING_HINT);
	finalizeReport(report);

	return { exitCode: 3, report };
}

/**
 * Run the browser lane.
 *
 * @param {{
 *   out?: string,
 *   variant?: string | null,
 *   modules?: string[],
 *   grep?: string | null,
 *   timeout?: number,
 *   runTimeout?: number,
 *   includeTests?: boolean,
 *   reporter?: string,
 *   mode?: "standalone" | "tauri" | string,
 *   browser?: string | null,
 *   replHost?: string,
 *   replPort?: number,
 *   bridgeURL?: string,
 *   harnessDir?: string,
 *   stageHarness?: boolean,
 *   repoRoot?: string,
 *   cwd?: string,
 *   env?: Record<string, string | undefined>,
 *   logger?: ((line: string) => void) | null,
 * }} [options]
 * @returns {{ exitCode: number, report: Record<string, any> } | Promise<{ exitCode: number, report: Record<string, any> }>}
 */
export function runBrowserLane(options = {}) {
	const hasOut =
		typeof options.out === "string" && options.out.trim().length > 0;
	const modeHint =
		options.mode ??
		process.env.LAND_TEST_BROWSER_MODE ??
		(options.replPort !== undefined || process.env.LAND_REPL_PORT
			? "tauri"
			: undefined);

	if (
		!hasOut &&
		!options.mode &&
		options.replPort === undefined &&
		!process.env.LAND_TEST_BROWSER_MODE &&
		!process.env.LAND_REPL_PORT
	) {
		return legacyResult(options);
	}

	return runBrowserLaneAsync({ ...options, mode: modeHint ?? "standalone" });
}

/**
 * @param {Parameters<typeof runBrowserLane>[0] & { mode: string }} options
 * @returns {Promise<{ exitCode: number, report: Record<string, any> }>}
 */
async function runBrowserLaneAsync(options) {
	const env = options.env ?? process.env;
	const {
		out,
		variant = null,
		modules: moduleFilters = [],
		grep: rawGrep = null,
		timeout = 5000,
		runTimeout = DEFAULT_RUN_TIMEOUT,
		includeTests = false,
		mode,
		browser = null,
		replHost = "127.0.0.1",
		bridgeURL = env.LAND_TEST_BRIDGE_URL ?? DEFAULT_BRIDGE_URL,
		harnessDir,
		stageHarness: stage = false,
		repoRoot = REPO_ROOT,
		cwd = process.cwd(),
		logger = null,
	} = options;

	const selection = {
		grep: rawGrep ?? null,
		modules: moduleFilters.length > 0 ? [...moduleFilters] : null,
	};

	let grep;

	try {
		grep = validateGrep(rawGrep);
	} catch (error) {
		const report = createReport({
			lane: LANE,
			nodeVersion: process.version,
			packageIdentity: null,
			selection,
			variant,
		});

		report.errors.push(
			error instanceof Error ? error.message : String(error),
		);
		finalizeReport(report);

		return { exitCode: 2, report };
	}

	selection.grep = grep;

	if (mode !== "standalone" && mode !== "tauri") {
		const report = createReport({
			lane: LANE,
			nodeVersion: process.version,
			packageIdentity: null,
			selection,
			variant,
		});

		report.errors.push(
			`unknown browser lane mode ${JSON.stringify(mode)} (expected standalone or tauri)`,
		);
		finalizeReport(report);

		return { exitCode: 2, report };
	}

	if (typeof out !== "string" || out.trim().length === 0) {
		const report = createReport({
			lane: LANE,
			nodeVersion: process.version,
			packageIdentity: null,
			selection,
			variant,
		});

		report.errors.push(
			"--out is required (the compiled out/vs or package Static/Application/vs directory)",
		);
		finalizeReport(report);

		return { exitCode: 2, report };
	}

	let resolved;
	let manifest;

	try {
		resolved = resolveOut(out, cwd);
		manifest = loadManifest(resolved.manifestPath);
	} catch (error) {
		const message = error instanceof Error ? error.message : String(error);
		const report = createReport({
			lane: LANE,
			nodeVersion: process.version,
			packageIdentity: null,
			selection,
			variant,
		});

		report.errors.push(message);
		finalizeReport(report);

		return {
			exitCode: error instanceof ManifestError ? 2 : 1,
			report,
		};
	}

	const manifestInfo = {
		generator: manifest.generator,
		moduleCount: manifest.modules.length,
		roots: manifest.roots,
		schema: manifest.schema,
	};
	const report = createReport({
		lane: LANE,
		manifestInfo,
		nodeVersion: process.version,
		packageIdentity: packageIdentityFor(resolved.outDir, repoRoot),
		selection,
		target: {
			manifest: toPosix(resolved.manifestPath),
			out: toPosix(resolved.outDir),
		},
		variant,
		warnings: [...manifest.warnings],
	});

	const rawEntries = readRawManifestEntries(resolved.manifestPath);
	const { selectedIDs, missingRequested } = selectModules(
		manifest,
		moduleFilters,
	);
	const orderedRecords = manifest.modules.filter(
		(record) => selectedIDs === null || selectedIDs.has(record.module),
	);
	const harnessPath = path.resolve(
		cwd,
		harnessDir ?? path.join(resolved.outDir, "land-test"),
	);
	const harnessSource = harnessDir
		? path.resolve(cwd, harnessDir)
		: HARNESS_SOURCE;
	let stageError = null;

	// Stage before eligibility checks so a module's required vendor assets are
	// visible to the requirement check below.
	if (mode === "standalone" && stage) {
		try {
			stageHarness(resolved.outDir, { source: harnessSource });
		} catch (error) {
			stageError = describeError(error).message;
			report.errors.push(stageError);
		}
	}

	/** @type {Map<string, ReturnType<typeof makeModuleResult>>} */
	const results = new Map();
	/** @type {Array<{ record: any, rawEntry: Record<string, any> | null }>} */
	const applicable = [];

	for (const record of orderedRecords) {
		const rawEntry = rawEntries.get(record.module) ?? null;
		const decision = browserEligibility(record, rawEntry);

		if (!decision.applicable) {
			results.set(
				record.module,
				makeModuleResult({
					kind: record.kind,
					layer: record.layer,
					module: record.module,
					reason: decision.reason,
					state: "not_applicable",
				}),
			);
			continue;
		}

		const file = moduleFilePath(resolved.outDir, record.module);

		if (!file) {
			results.set(
				record.module,
				makeModuleResult({
					failures: [
						{
							message: `invalid module id: ${record.module}`,
							title: record.module,
							type: "load",
						},
					],
					kind: record.kind,
					layer: record.layer,
					module: record.module,
					state: "error",
				}),
			);
			continue;
		}

		if (!fs.existsSync(file)) {
			results.set(
				record.module,
				makeModuleResult({
					failures: [
						{
							message: `compiled module not found: ${toPosix(file)}`,
							title: record.module,
							type: "missing",
						},
					],
					kind: record.kind,
					layer: record.layer,
					module: record.module,
					state: "missing",
				}),
			);
			continue;
		}

		if (
			mode === "standalone" ||
			fs.existsSync(path.join(harnessPath, "harness.html"))
		) {
			const missingAssets = browserRequirementAssets(rawEntry).filter(
				(asset) =>
					!fs.existsSync(
						path.join(harnessPath, "vendor", asset.asset),
					),
			);

			if (missingAssets.length > 0) {
				results.set(
					record.module,
					makeModuleResult({
						failures: [
							{
								message: `required browser asset(s) missing from staged harness: ${missingAssets
									.map(
										(asset) =>
											`vendor/${asset.asset} (${asset.packageName})`,
									)
									.join(", ")}`,
								title: record.module,
								type: "load",
							},
						],
						kind: record.kind,
						layer: record.layer,
						module: record.module,
						state: "error",
					}),
				);
				continue;
			}
		}

		applicable.push({ rawEntry, record });
	}

	const missingEntries = missingRequested.map((requested) =>
		makeModuleResult({
			failures: [
				{
					message: `module not found in manifest: ${requested}`,
					title: requested,
					type: "missing",
				},
			],
			kind: "test",
			layer: deriveLayer(requested),
			module: requested,
			state: "missing",
		}),
	);

	const assemble = () => {
		report.modules = [
			...orderedRecords.map((record) => results.get(record.module)),
			...missingEntries,
		];
	};

	if (manifest.modules.length === 0) {
		report.errors.push(
			`manifest lists no test modules: ${toPosix(resolved.manifestPath)}`,
		);
	}

	if (applicable.length === 0) {
		assemble();
		finalizeReport(report);

		return { exitCode: report.ok ? 0 : 1, report };
	}

	const failApplicable = (message) => {
		const described = describeError(message);

		for (const { record } of applicable) {
			/** @type {Record<string, unknown>} */
			const failure = {
				message: described.message,
				title: record.module,
				type: "load",
			};

			if (described.stack) {
				failure.stack = described.stack;
			}

			results.set(
				record.module,
				makeModuleResult({
					failures: [failure],
					kind: record.kind,
					layer: record.layer,
					module: record.module,
					state: "error",
				}),
			);
		}
	};

	/** @type {Record<string, unknown>} */
	const runnerOptions = {
		case_timeout_ms: timeout,
		include_tests: Boolean(includeTests),
		timeout_ms: runTimeout,
	};

	if (grep !== null) {
		runnerOptions.grep = grep;
	}

	/** @type {Map<string, Record<string, any>>} */
	const rawReports = new Map();
	const progress = (line) => {
		if (typeof logger === "function") {
			logger(line);
		}
	};

	if (mode === "standalone") {
		if (stageError) {
			failApplicable(stageError);
		}

		if (report.errors.length === 0) {
			const missing = missingHarnessFiles(resolved.outDir);

			if (missing.length > 0) {
				const message = `browser harness is not staged in ${toPosix(path.join(resolved.outDir, "land-test"))} (missing: ${missing.join(", ")}). Run Rest with LandTestMode=1 or pass --stage-harness.`;

				report.errors.push(message);
				failApplicable(message);
			}
		}

		let browserPath = null;

		if (report.errors.length === 0) {
			browserPath = findBrowser({ env, explicit: browser });

			if (!browserPath) {
				const message =
					"no installed Chromium-family browser found for the standalone browser lane: install Microsoft Edge or Google Chrome, or pass --browser <path> / set LAND_TEST_BROWSER";

				report.errors.push(message);
				failApplicable(message);
			}
		}

		if (report.errors.length === 0) {
			/** @type {Awaited<ReturnType<typeof startStaticServer>> | null} */
			let server = null;
			/** @type {Awaited<ReturnType<typeof launchHeadlessBrowser>> | null} */
			let session = null;

			try {
				server = await startStaticServer({
					outDir: resolved.outDir,
					outRoot: resolved.outRoot,
					repoRoot,
				});

				const startSession = async () => {
					session = await launchHeadlessBrowser({
						browserPath,
						env,
					});
				};

				try {
					await startSession();
				} catch (error) {
					const message = `cannot launch headless browser ${browserPath}: ${describeError(error).message}`;

					report.errors.push(message);
					failApplicable(message);
				}

				if (report.errors.length === 0 && session) {
					for (const { record } of applicable) {
						if (!session) {
							const message =
								"headless browser session ended before this module ran";

							rawReports.set(
								record.module,
								errorRawReport(
									record.module,
									record.layer,
									new Error(message),
									"headless-browser",
								),
							);
							continue;
						}

						try {
							const raw = await runModuleInBrowser(
								session,
								server.url,
								record.module,
								{
									...runnerOptions,
									host: "headless-browser",
								},
								{ runTimeout },
							);

							rawReports.set(record.module, raw);
							progress(
								`browser ${record.module}: ${raw.state} passed=${raw.passed} failed=${raw.failed} pending=${raw.pending} (${raw.duration_ms}ms)`,
							);
						} catch (error) {
							rawReports.set(
								record.module,
								errorRawReport(
									record.module,
									record.layer,
									error,
									"headless-browser",
								),
							);
							progress(
								`browser ${record.module}: error ${describeError(error).message}`,
							);

							const message =
								error instanceof Error
									? error.message
									: String(error);

							if (
								session.exited() ||
								/timed out|timeout|closed|target|context/i.test(
									message,
								)
							) {
								try {
									await session.close();
								} catch {
									// ignore
								}

								session = null;

								try {
									await startSession();
								} catch (relaunchError) {
									const relaunchMessage = `cannot relaunch headless browser: ${describeError(relaunchError).message}`;

									report.errors.push(relaunchMessage);
									session = null;
								}
							}
						}
					}
				}
			} catch (error) {
				const message = `standalone browser lane host failure: ${describeError(error).message}`;

				report.errors.push(message);

				for (const { record } of applicable) {
					if (
						!rawReports.has(record.module) &&
						!results.has(record.module)
					) {
						rawReports.set(
							record.module,
							errorRawReport(
								record.module,
								record.layer,
								error,
								"headless-browser",
							),
						);
					}
				}
			} finally {
				if (session) {
					try {
						await session.close();
					} catch {
						// ignore
					}
				}

				if (server) {
					try {
						await server.close();
					} catch {
						// ignore
					}
				}
			}
		}
	} else {
		const rawPort =
			options.replPort ?? env.LAND_REPL_PORT ?? DEFAULT_REPL_PORT;
		const port = Number(rawPort);

		if (!Number.isInteger(port) || port <= 0 || port > 65535) {
			const message = `invalid DebugREPL port ${JSON.stringify(rawPort)} (expected 1-65535; use --port or LAND_REPL_PORT)`;

			report.errors.push(message);
			failApplicable(message);
		} else {
			const missing = missingHarnessFiles(resolved.outDir);

			if (missing.length > 0) {
				report.warnings.push(
					`staged harness files are missing from ${toPosix(path.join(resolved.outDir, "land-test"))} (${missing.join(", ")}); the running package must contain them or the bridge import will fail`,
				);
			}

			/** @type {ReplClient | null} */
			let client = null;

			try {
				client = await ReplClient.connect({
					host: replHost,
					port,
				});
				await loadBridge(client, bridgeURL);
			} catch (error) {
				const message = describeError(error).message;

				report.errors.push(message);
				failApplicable(message);
				client?.close();
				client = null;
			}

			if (client) {
				let connectionBroken = false;

				try {
					for (const { record } of applicable) {
						if (connectionBroken) {
							rawReports.set(
								record.module,
								errorRawReport(
									record.module,
									record.layer,
									new Error(
										"DebugREPL connection was abandoned after an earlier timeout or disconnect",
									),
									"workbench-iframe",
								),
							);
							continue;
						}

						try {
							const raw = await runModuleViaRepl(
								client,
								record.module,
								runnerOptions,
								{ runTimeout },
							);

							rawReports.set(record.module, raw);
							progress(
								`browser[tauri] ${record.module}: ${raw.state} passed=${raw.passed} failed=${raw.failed} pending=${raw.pending} (${raw.duration_ms}ms)`,
							);
						} catch (error) {
							rawReports.set(
								record.module,
								errorRawReport(
									record.module,
									record.layer,
									error,
									"workbench-iframe",
								),
							);
							progress(
								`browser[tauri] ${record.module}: error ${describeError(error).message}`,
							);

							const message =
								error instanceof Error
									? error.message
									: String(error);

							if (
								/timed out|closed|abandon|DebugREPL/i.test(
									message,
								)
							) {
								connectionBroken = true;
							}
						}
					}
				} finally {
					client.close();
				}
			}
		}
	}

	for (const { record } of applicable) {
		if (results.has(record.module)) {
			continue;
		}

		const raw = rawReports.get(record.module);

		if (!raw) {
			results.set(
				record.module,
				makeModuleResult({
					failures: [
						{
							message: `module was not run (${mode} lane produced no report)`,
							title: record.module,
							type: "load",
						},
					],
					kind: record.kind,
					layer: record.layer,
					module: record.module,
					state: "error",
				}),
			);
			continue;
		}

		results.set(
			record.module,
			adaptBrowserModuleReport(
				raw,
				{
					kind: record.kind,
					layer: record.layer,
					module: record.module,
				},
				{ grep },
			),
		);
	}

	assemble();

	const selectedTests = report.modules.reduce(
		(total, module) =>
			total + module.passed + module.failed + module.pending,
		0,
	);
	const allNotApplicable =
		report.modules.length > 0 &&
		report.modules.every((module) => module.state === "not_applicable");
	const hasFailingModule = report.modules.some((module) =>
		["failed", "error", "missing", "empty"].includes(module.state),
	);

	if (selectedTests === 0 && !allNotApplicable) {
		if (grep !== null) {
			report.errors.push(`grep ${JSON.stringify(grep)} matched no tests`);
		} else if (!hasFailingModule) {
			report.errors.push("no tests were selected");
		}
	}

	finalizeReport(report);

	return { exitCode: report.ok ? 0 : 1, report };
}

const USAGE = `Usage:
  node Script/Test/lanes/browser.mjs --mode <standalone|tauri> --out <compiled out/vs or package Static/Application/vs> [options]
  node Script/Test/run.mjs --lane browser --out <compiled out/vs> [--module <id>] [--grep <text>] [--json <path>] ...

Options:
  --mode <name>        standalone (headless Edge/Chrome via CDP; default) or tauri (DebugREPL bridge in a running Mountain)
  --out <dir>          compiled out/vs or package Static/Application/vs (or the parent containing vs/land-test)
  --variant <name>     package variant identity recorded in the report
  --module <id>        run only this manifest module id; repeatable, comma-separated values allowed
  --grep <text>        only run tests whose full title matches (string or /regex/flags)
  --timeout <ms>       Mocha test timeout in milliseconds (default: 5000, or 30000 in CI)
  --run-timeout <ms>   whole-module/bridge timeout in milliseconds (default: 60000)
  --include-tests      include per-test outcomes in each module entry
  --json <path|->      write the report to <path>; '-' prints only the report to stdout
                       (default: Target/tmp/land-test/browser.report.json under the Land root)
  --reporter <name>    'spec' prints per-module progress; 'none' is quiet (default: spec, or none with --json -)
  --browser <exe>      browser executable for standalone mode (default: $LAND_TEST_BROWSER, else installed Edge/Chrome/Chromium/Brave)
  --port <n>           DebugREPL loopback port for tauri mode (default: $LAND_REPL_PORT, else 5051)
  --bridge-url <url>   staged bridge URL for tauri mode (default: /Static/Application/vs/land-test/bridge.js)
  --harness <dir>      Sky harness source directory (default: Element/Sky/Source/Workbench/TestHarness)
  --stage-harness      copy the harness + vendor/ assets into <out>/vs/land-test before running standalone
  --help, -h           show this help

Environment: LAND_TEST_BROWSER_MODE, LAND_TEST_BROWSER, LAND_REPL_PORT, LAND_TEST_BRIDGE_URL.
Exit codes: 0 ok; 1 test/run failure; 2 usage/manifest error; 3 legacy no-out invocation.`;

class CLIUsageError extends Error {}

/**
 * @param {string[]} argv
 */
function parseCLIArgs(argv) {
	const args = {
		bridgeURL: undefined,
		browser: undefined,
		grep: undefined,
		harnessDir: undefined,
		help: false,
		includeTests: false,
		json: undefined,
		mode: undefined,
		modules: [],
		out: undefined,
		port: undefined,
		replHost: undefined,
		reporter: undefined,
		runTimeout: undefined,
		stageHarness: false,
		timeout: undefined,
		variant: undefined,
	};
	const values = new Map([
		["--mode", "mode"],
		["--out", "out"],
		["--variant", "variant"],
		["--module", "module"],
		["--grep", "grep"],
		["--json", "json"],
		["--timeout", "timeout"],
		["--run-timeout", "runTimeout"],
		["--reporter", "reporter"],
		["--browser", "browser"],
		["--port", "port"],
		["--bridge-url", "bridgeURL"],
		["--harness", "harnessDir"],
		["--repl-host", "replHost"],
	]);

	for (let index = 0; index < argv.length; index++) {
		const arg = argv[index];

		if (arg === "--help" || arg === "-h") {
			args.help = true;
			continue;
		}

		if (arg === "--include-tests") {
			args.includeTests = true;
			continue;
		}

		if (arg === "--stage-harness") {
			args.stageHarness = true;
			continue;
		}

		if (arg === "--") {
			throw new CLIUsageError(
				"positional arguments are not supported; use --out, --module and --grep",
			);
		}

		let name = arg;
		let value;

		if (arg.startsWith("--")) {
			const equals = arg.indexOf("=");

			if (equals > 0) {
				name = arg.slice(0, equals);
				value = arg.slice(equals + 1);
			}
		}

		const key = values.get(name);

		if (!key) {
			throw new CLIUsageError(`unknown option ${name}`);
		}

		if (value === undefined) {
			if (index + 1 >= argv.length) {
				throw new CLIUsageError(`option ${name} requires a value`);
			}

			value = argv[++index];
		}

		if (key === "module") {
			args.modules.push(value);
		} else {
			args[key] = value;
		}
	}

	return args;
}

async function main() {
	let args;

	try {
		args = parseCLIArgs(process.argv.slice(2));
	} catch (error) {
		console.error(`land-test[browser]: ${error.message}`);
		console.error(USAGE);
		process.exitCode = 2;
		return;
	}

	if (args.help) {
		console.log(USAGE);
		return;
	}

	const ci = Boolean(
		process.env.BUILD_ARTIFACTSTAGINGDIRECTORY ||
		process.env.GITHUB_WORKSPACE,
	);
	const timeout =
		args.timeout !== undefined ? Number(args.timeout) : ci ? 30000 : 5000;
	const runTimeout =
		args.runTimeout !== undefined
			? Number(args.runTimeout)
			: DEFAULT_RUN_TIMEOUT;
	const jsonPath =
		args.json ??
		path.join(
			REPO_ROOT,
			"Target",
			"tmp",
			"land-test",
			"browser.report.json",
		);
	const reporter = args.reporter ?? (jsonPath === "-" ? "none" : "spec");
	const variant = args.variant ?? process.env.LAND_TEST_VARIANT ?? null;

	if (
		!Number.isFinite(timeout) ||
		timeout < 0 ||
		!Number.isInteger(timeout)
	) {
		console.error(
			`land-test[browser]: --timeout must be a non-negative integer number of milliseconds (got ${JSON.stringify(args.timeout)})`,
		);
		process.exitCode = 2;
		return;
	}

	if (
		!Number.isFinite(runTimeout) ||
		runTimeout <= 0 ||
		!Number.isInteger(runTimeout)
	) {
		console.error(
			`land-test[browser]: --run-timeout must be a positive integer number of milliseconds (got ${JSON.stringify(args.runTimeout)})`,
		);
		process.exitCode = 2;
		return;
	}

	let result;

	try {
		result = await runBrowserLane({
			bridgeURL: args.bridgeURL,
			browser: args.browser ?? null,
			cwd: process.cwd(),
			grep: args.grep ?? null,
			harnessDir: args.harnessDir,
			includeTests: args.includeTests,
			logger: reporter === "none" ? null : (line) => console.log(line),
			mode:
				args.mode ?? process.env.LAND_TEST_BROWSER_MODE ?? "standalone",
			modules: args.modules,
			out: args.out,
			replHost: args.replHost,
			replPort: args.port !== undefined ? Number(args.port) : undefined,
			repoRoot: REPO_ROOT,
			reporter,
			runTimeout,
			stageHarness: args.stageHarness,
			timeout,
			variant,
		});
	} catch (error) {
		console.error(
			`land-test[browser]: unexpected lane failure: ${error instanceof Error ? error.stack : String(error)}`,
		);
		process.exitCode = 1;
		return;
	}

	const { report, exitCode } = result;
	let written;

	try {
		written = writeReport(jsonPath, report, process.cwd());
	} catch (error) {
		console.error(
			`land-test[browser]: cannot write report ${jsonPath}: ${error instanceof Error ? error.message : String(error)}`,
		);
		process.exitCode = 1;
		return;
	}

	if (jsonPath === "-") {
		process.stdout.write(written.text);
	} else {
		console.log(
			`land-test[browser] ${report.ok ? "ok" : "FAILED"} passed=${report.totals.passed} failed=${report.totals.failed} pending=${report.totals.pending} notApplicable=${report.totals.notApplicable} modules=${report.totals.modules} report=${written.path}`,
		);
	}

	for (const error of report.errors) {
		console.error(`land-test[browser] error: ${error}`);
	}

	for (const warning of report.warnings ?? []) {
		if (reporter !== "none") {
			console.error(`land-test[browser] warning: ${warning}`);
		}
	}

	process.exitCode = exitCode;
}

const isMain =
	typeof process.argv[1] === "string" &&
	path.resolve(process.argv[1]) === fileURLToPath(import.meta.url);

if (isMain) {
	await main();
}
