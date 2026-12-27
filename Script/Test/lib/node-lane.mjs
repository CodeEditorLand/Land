/**
 * # Script/Test/lib/node-lane.mjs: run staged upstream Node tests with real Mocha
 *
 * ## Contract
 *
 * - `runNodeLane(options) -> Promise<{ exitCode, report }>`: selects manifest
 *   modules for the Node lane, refuses Node < the upstream required major,
 *   installs the upstream Node runner globals, loads each compiled module
 *   with Mocha's TDD interface events, runs Mocha once, and returns a
 *   `land.test.report.v1` report.
 * - `checkNodeVersion(version, requiredMajor)`: pure runtime gate.
 * - `requiredNodeMajor(repoRoot)`: reads the upstream `remote/package.json`
 *   `nativeBuild.target` (24 today), falling back to 24.
 * - `selectModules(manifest, filters)`: module selection by manifest id.
 *
 * ## Globals installed (upstream `test/unit/node/index.ts` compatible)
 *
 * `_VSCODE_FILE_ROOT`, `_VSCODE_PRODUCT_JSON`, `_VSCODE_PACKAGE_JSON`,
 * `_VSCODE_NLS_MESSAGES` (when the out root has `nls.messages.json`),
 * `__readFileInTests`, `__writeFileInTests`, `__readDirInTests`,
 * `__unlinkInTests`, `__mkdirPInTests`.
 *
 * ## Exit codes
 *
 * 0 = ok; 1 = test/run failure (failing tests, missing module, load error,
 * unexpected zero tests, Node too old); 2 = usage/manifest error; 3 = lane
 * host adapter not wired (stubs only).
 *
 * ## Limits / deliberate deviations from upstream
 *
 * - Upstream's `Loader` and `Errors` synthetic suites are represented as
 *   top-level `errors` entries instead of extra passing tests, so totals count
 *   only real upstream tests. The product `vs/base/common/errors.js`
 *   unexpected-error handler is installed when present.
 * - Load errors are recorded per module and remaining modules still load, so
 *   one broken module does not hide the rest of the report; the run still
 *   fails.
 * - Parallel workers / reruns / coverage from upstream are out of scope here.
 */

import fs from "node:fs";
import path from "node:path";
import { createRequire } from "node:module";
import { pathToFileURL } from "node:url";
import { nodeEligibility } from "./eligibility.mjs";
import {
	deriveLayer,
	loadManifest,
	ManifestError,
	moduleFilePath,
	normalizeModuleId,
	packageIdentityFor,
	resolveOut,
} from "./manifest.mjs";
import {
	createReport,
	describeError,
	finalizeReport,
	makeModuleResult,
} from "./report.mjs";

export const NODE_LANE = "node";

/** Fallback required major if the upstream `remote/package.json` is absent. */
export const DEFAULT_REQUIRED_NODE_MAJOR = 24;

/**
 * The major Node version upstream requires for its Node unit runner, read from
 * `remote/package.json` `nativeBuild.target` (24.23.0 today).
 *
 * @param {string} repoRoot
 * @returns {number}
 */
export function requiredNodeMajor(repoRoot) {
	const candidates = [
		path.join(
			repoRoot,
			"Dependency",
			"Microsoft",
			"Dependency",
			"Editor",
			"remote",
			"package.json",
		),
	];

	for (const candidate of candidates) {
		try {
			const parsed = JSON.parse(fs.readFileSync(candidate, "utf8"));
			const match = /^v?(\d+)\./.exec(
				String(parsed?.nativeBuild?.target ?? ""),
			);

			if (match) {
				return Number(match[1]);
			}
		} catch {
			// fall through to the constant
		}
	}

	return DEFAULT_REQUIRED_NODE_MAJOR;
}

/**
 * Pure Node runtime gate. Upstream Node unit tests require Node >= 24; the
 * runner reports the version and refuses older Node rather than bypassing the
 * check.
 *
 * @param {string} [version]
 * @param {number} [requiredMajor]
 * @returns {{ ok: boolean, major: number | null, message: string | null }}
 */
export function checkNodeVersion(
	version = process.version,
	requiredMajor = DEFAULT_REQUIRED_NODE_MAJOR,
) {
	const major = Number(/^v?(\d+)\./.exec(String(version))?.[1]);

	if (!Number.isFinite(major)) {
		return {
			major: null,
			message: `cannot determine the Node.js major version from ${JSON.stringify(version)}; the node lane requires Node >= ${requiredMajor}`,
			ok: false,
		};
	}

	if (major < requiredMajor) {
		return {
			major,
			message: `node.js unit tests require a major node.js version of ${requiredMajor} (your version is: ${major}); refusing to bypass the upstream runtime check`,
			ok: false,
		};
	}

	return { major, message: null, ok: true };
}

/**
 * @param {string} value
 * @returns {string}
 */
function toPosix(value) {
	return value.replace(/\\/g, "/");
}

/**
 * @param {string} file
 * @returns {string}
 */
function fsKey(file) {
	const absolute = toPosix(path.resolve(file));

	return process.platform === "win32" ? absolute.toLowerCase() : absolute;
}

/**
 * @param {string} file
 * @returns {any}
 */
function readJson(file) {
	try {
		return JSON.parse(fs.readFileSync(file, "utf8"));
	} catch {
		return undefined;
	}
}

/**
 * Resolve the upstream-compatible VS Code metadata globals for a compiled
 * `vs` directory.
 *
 * @param {string} repoRoot
 * @param {string} vsDir
 * @param {string} outRoot
 */
export function resolveVscodeGlobals(repoRoot, vsDir, outRoot) {
	const editorRoot = path.join(
		repoRoot,
		"Dependency",
		"Microsoft",
		"Dependency",
		"Editor",
	);
	const productCandidates = [
		path.join(path.dirname(outRoot), "product.json"),
		path.join(outRoot, "product.json"),
		path.join(vsDir, "product.json"),
		path.join(editorRoot, "product.json"),
		path.join(repoRoot, "product.json"),
	];
	const packageCandidates = [
		path.join(path.dirname(outRoot), "package.json"),
		path.join(outRoot, "package.json"),
		path.join(vsDir, "package.json"),
		path.join(editorRoot, "package.json"),
		path.join(repoRoot, "package.json"),
	];

	/** @type {{ path: string, json: any } | undefined} */
	let product;
	/** @type {{ path: string, json: any } | undefined} */
	let packageJson;

	for (const candidate of productCandidates) {
		const json = readJson(candidate);

		if (json && typeof json === "object") {
			product = { json, path: candidate };
			break;
		}
	}

	for (const candidate of packageCandidates) {
		const json = readJson(candidate);

		if (json && typeof json === "object") {
			packageJson = { json, path: candidate };
			break;
		}
	}

	const nlsPath = path.join(outRoot, "nls.messages.json");
	const nlsMessages = fs.existsSync(nlsPath) ? readJson(nlsPath) : undefined;

	return {
		fileRootUrl: pathToFileURL(outRoot).href,
		nlsMessages,
		outRoot,
		packageJson: packageJson?.json ?? {},
		packagePath: packageJson?.path ?? null,
		productJson: product?.json ?? {},
		productPath: product?.path ?? null,
	};
}

/**
 * Install the upstream Node runner globals on `globalThis`.
 *
 * @param {ReturnType<typeof resolveVscodeGlobals>} globals
 */
export function installNodeGlobals(globals) {
	Object.assign(globalThis, {
		_VSCODE_FILE_ROOT: globals.fileRootUrl,
		_VSCODE_PACKAGE_JSON: globals.packageJson,
		_VSCODE_PRODUCT_JSON: globals.productJson,
		__mkdirPInTests: (dir) => fs.promises.mkdir(dir, { recursive: true }),
		__readDirInTests: (dir) => fs.promises.readdir(dir),
		__readFileInTests: (file) => fs.promises.readFile(file, "utf-8"),
		__unlinkInTests: (file) => fs.promises.unlink(file),
		__writeFileInTests: (file, contents) =>
			fs.promises.writeFile(file, contents),
	});

	if (globals.nlsMessages !== undefined) {
		Object.assign(globalThis, {
			_VSCODE_NLS_MESSAGES: globals.nlsMessages,
		});
	}
}

/**
 * @returns {Promise<any>}
 */
async function loadMocha() {
	try {
		const imported = await import("mocha");
		const Mocha = imported.default ?? imported;

		if (typeof Mocha !== "function") {
			throw new Error("mocha did not export a constructor");
		}

		return Mocha;
	} catch (error) {
		throw new Error(
			`cannot load mocha from workspace dependencies: ${error instanceof Error ? error.message : String(error)}. Run pnpm install (the root devDependencies pin mocha 12.0.3).`,
		);
	}
}

/**
 * @returns {string | null}
 */
function mochaVersion() {
	try {
		const require = createRequire(import.meta.url);
		const parsed = JSON.parse(
			fs.readFileSync(require.resolve("mocha/package.json"), "utf8"),
		);

		return typeof parsed.version === "string" ? parsed.version : null;
	} catch {
		return null;
	}
}

/** A Mocha reporter that prints nothing, for machine-only runs. */
function NoopReporter() {}

/**
 * Select manifest modules by id filters.
 *
 * @param {{ modules: Array<{ module: string }> }} manifest
 * @param {string[]} filters
 * @returns {{ selectedIds: Set<string> | null, missingRequested: string[] }}
 */
export function selectModules(manifest, filters = []) {
	if (!Array.isArray(filters) || filters.length === 0) {
		return { missingRequested: [], selectedIds: null };
	}

	const byId = new Map(
		manifest.modules.map((record) => [record.module, record]),
	);
	/** @type {Set<string>} */
	const selectedIds = new Set();
	/** @type {string[]} */
	const missingRequested = [];

	for (const rawFilter of filters) {
		for (const part of String(rawFilter).split(",")) {
			const requested = normalizeModuleId(part);

			if (!requested) {
				continue;
			}

			const candidates = [requested];

			if (requested.startsWith("vs/")) {
				candidates.push(requested.slice(3));
			} else {
				candidates.push(`vs/${requested}`);
			}

			const found = candidates
				.map((candidate) => byId.get(candidate))
				.find(Boolean);

			if (found) {
				selectedIds.add(found.module);
			} else if (!missingRequested.includes(requested)) {
				missingRequested.push(requested);
			}
		}
	}

	return { missingRequested, selectedIds };
}

/**
 * Run the Node lane.
 *
 * @param {{
 *   out: string,
 *   variant?: string | null,
 *   modules?: string[],
 *   grep?: string | null,
 *   timeout?: number,
 *   reporter?: string,
 *   includeTests?: boolean,
 *   repoRoot: string,
 *   cwd?: string,
 * }} options
 * @returns {Promise<{ exitCode: number, report: Record<string, any> }>}
 */
export async function runNodeLane(options) {
	const {
		out,
		variant = null,
		modules: moduleFilters = [],
		grep = null,
		timeout = 5000,
		reporter = "spec",
		includeTests = false,
		repoRoot,
		cwd = process.cwd(),
	} = options;
	const nodeVersion = process.version;
	const requiredMajor = requiredNodeMajor(repoRoot);
	const versionCheck = checkNodeVersion(nodeVersion, requiredMajor);

	/** @type {ReturnType<typeof resolveOut> | undefined} */
	let resolved;
	/** @type {ReturnType<typeof loadManifest> | undefined} */
	let manifest;

	try {
		resolved = resolveOut(out, cwd);
		manifest = loadManifest(resolved.manifestPath);
	} catch (error) {
		const message = error instanceof Error ? error.message : String(error);
		const report = createReport({
			lane: NODE_LANE,
			manifestInfo: null,
			nodeVersion,
			packageIdentity: null,
			selection: {
				grep: grep ?? null,
				modules: moduleFilters.length > 0 ? [...moduleFilters] : null,
			},
			target: resolved
				? {
						manifest: toPosix(resolved.manifestPath),
						out: toPosix(resolved.outDir),
					}
				: null,
			variant,
			warnings: [],
		});
		report.errors.push(message);
		finalizeReport(report);

		return { exitCode: error instanceof ManifestError ? 2 : 1, report };
	}

	const manifestInfo = {
		generator: manifest.generator,
		moduleCount: manifest.modules.length,
		roots: manifest.roots,
		schema: manifest.schema,
	};
	const report = createReport({
		lane: NODE_LANE,
		manifestInfo,
		nodeVersion,
		packageIdentity: packageIdentityFor(resolved.outDir, repoRoot),
		selection: {
			grep: grep ?? null,
			modules: moduleFilters.length > 0 ? [...moduleFilters] : null,
		},
		target: {
			manifest: toPosix(resolved.manifestPath),
			out: toPosix(resolved.outDir),
		},
		variant,
		warnings: [...manifest.warnings],
	});

	if (!versionCheck.ok) {
		report.errors.push(versionCheck.message);
		finalizeReport(report);

		return { exitCode: 1, report };
	}

	const { selectedIds, missingRequested } = selectModules(
		manifest,
		moduleFilters,
	);
	const orderedRecords = manifest.modules.filter(
		(record) => selectedIds === null || selectedIds.has(record.module),
	);
	const recordsById = new Map(
		manifest.modules.map((record) => [record.module, record]),
	);
	/** @type {Map<string, ReturnType<typeof makeModuleResult>>} */
	const results = new Map();
	/** @type {Array<{ record: any, file: string }>} */
	const applicable = [];

	for (const record of orderedRecords) {
		const decision = nodeEligibility(record);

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

		applicable.push({ file, record });
	}

	/** @type {Array<ReturnType<typeof makeModuleResult>>} */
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

		if (
			report.errors.length === 0 &&
			missingEntries.length === 0 &&
			!report.modules.some((module) => module.state !== "not_applicable")
		) {
			// Either every selected module is host-inapplicable (expected empty)
			// or nothing was selected; the latter is already caught above.
		}

		finalizeReport(report);

		return { exitCode: report.ok ? 0 : 1, report };
	}

	let Mocha;

	try {
		Mocha = await loadMocha();
	} catch (error) {
		const described = describeError(error);

		for (const { record } of applicable) {
			results.set(
				record.module,
				makeModuleResult({
					failures: [
						{
							message: described.message,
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
		}

		report.errors.push(described.message);
		assemble();
		finalizeReport(report);

		return { exitCode: 1, report };
	}

	const version = mochaVersion();

	if (version) {
		report.mochaVersion = version;
	}

	let mocha;

	try {
		mocha = new Mocha({
			color: process.stdout.isTTY === true,
			failZero: false,
			grep: grep ?? undefined,
			reporter: reporter === "none" ? NoopReporter : reporter,
			timeout,
			ui: "tdd",
		});
	} catch (error) {
		const described = describeError(error);
		report.errors.push(`cannot configure Mocha: ${described.message}`);

		for (const { record } of applicable) {
			results.set(
				record.module,
				makeModuleResult({
					failures: [
						{
							message: `not run: ${described.message}`,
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
		}

		assemble();
		finalizeReport(report);

		return { exitCode: 2, report };
	}

	const globals = resolveVscodeGlobals(
		repoRoot,
		resolved.outDir,
		resolved.outRoot,
	);

	if (!globals.productPath) {
		report.warnings.push(
			"product.json not found; _VSCODE_PRODUCT_JSON is an empty object",
		);
	}

	if (!globals.packagePath) {
		report.warnings.push(
			"package.json not found; _VSCODE_PACKAGE_JSON is an empty object",
		);
	}

	installNodeGlobals(globals);

	/** @type {Array<{ kind: string, message: string, stack?: string }>} */
	const processErrors = [];
	/** @type {Array<{ message: string, stack?: string }>} */
	const unexpectedErrors = [];

	const onUncaught = (error) => {
		const described = describeError(error);
		processErrors.push({ kind: "uncaughtException", ...described });
	};

	const onUnhandled = (reason) => {
		const described = describeError(reason);
		processErrors.push({ kind: "unhandledRejection", ...described });
	};

	process.on("uncaughtException", onUncaught);
	process.on("unhandledRejection", onUnhandled);

	// Upstream installs the product unexpected-error handler so errors swallowed
	// by VS Code's error handler still fail the run. Do the same when the
	// compiled product tree provides it.
	const productErrorsPath = path.join(
		resolved.outDir,
		"base",
		"common",
		"errors.js",
	);

	if (fs.existsSync(productErrorsPath)) {
		try {
			const errorsModule = await import(
				pathToFileURL(productErrorsPath).href
			);

			if (typeof errorsModule.setUnexpectedErrorHandler === "function") {
				errorsModule.setUnexpectedErrorHandler((error) => {
					unexpectedErrors.push(describeError(error));
				});
			}
		} catch (error) {
			report.warnings.push(
				`could not install the product unexpected-error handler: ${describeError(error).message}`,
			);
		}
	}

	/** @type {Map<string, { passed: number, failed: number, pending: number, failures: Array<Record<string, unknown>>, tests: Array<{ title: string, state: string, durationMs: number }>, testEntries: WeakMap<object, { title: string, state: string, durationMs: number }>, durationMs: number }>} */
	const stats = new Map();
	/** @type {Map<string, any>} */
	const fileToRecord = new Map();
	/** @type {WeakSet<object>} */
	const passedTests = new WeakSet();

	/**
	 * @param {any} record
	 */
	const ensureStats = (record) => {
		let entry = stats.get(record.module);

		if (!entry) {
			entry = {
				durationMs: 0,
				failed: 0,
				failures: [],
				passed: 0,
				pending: 0,
				testEntries: new WeakMap(),
				tests: [],
			};
			stats.set(record.module, entry);
		}

		return entry;
	};

	/**
	 * @param {any} runnable
	 * @returns {string | undefined}
	 */
	const fileOf = (runnable) => {
		let current = runnable;

		while (current) {
			if (typeof current.file === "string" && current.file.length > 0) {
				return current.file;
			}

			current = current.parent;
		}

		return undefined;
	};

	/**
	 * @param {any} runnable
	 * @returns {any | undefined}
	 */
	const recordFor = (runnable) => {
		const file = fileOf(runnable);

		if (!file) {
			return undefined;
		}

		const direct = fileToRecord.get(fsKey(file));

		if (direct) {
			return direct;
		}

		const relative = toPosix(
			path.relative(resolved.outDir, path.resolve(file)),
		).replace(/\.js$/, "");

		if (relative && !relative.startsWith("..")) {
			return (
				recordsById.get(`vs/${relative}`) ?? recordsById.get(relative)
			);
		}

		return undefined;
	};

	for (const { record, file } of applicable) {
		fileToRecord.set(fsKey(file), record);

		try {
			mocha.suite.emit(
				Mocha.Suite.constants.EVENT_FILE_PRE_REQUIRE,
				globalThis,
				path.resolve(file),
				mocha,
			);
			const loaded = await import(pathToFileURL(path.resolve(file)).href);
			mocha.suite.emit(
				Mocha.Suite.constants.EVENT_FILE_REQUIRE,
				loaded,
				path.resolve(file),
				mocha,
			);
			mocha.suite.emit(
				Mocha.Suite.constants.EVENT_FILE_POST_REQUIRE,
				globalThis,
				path.resolve(file),
				mocha,
			);
		} catch (error) {
			const described = describeError(error);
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
	}

	const failureCount = await new Promise((resolve) => {
		let runner;

		try {
			runner = mocha.run((failures) => resolve(failures));
		} catch (error) {
			const described = describeError(error);
			report.errors.push(`Mocha failed to start: ${described.message}`);
			resolve(0);
			return;
		}

		runner.on("pass", (test) => {
			const record = recordFor(test);

			if (!record) {
				return;
			}

			const entry = ensureStats(record);
			entry.passed++;
			entry.durationMs +=
				typeof test.duration === "number" && test.duration > 0
					? test.duration
					: 0;
			passedTests.add(test);

			if (includeTests) {
				const item = {
					durationMs: test.duration ?? 0,
					state: "passed",
					title: test.fullTitle(),
				};
				entry.tests.push(item);
				entry.testEntries.set(test, item);
			}
		});

		runner.on("pending", (test) => {
			const record = recordFor(test);

			if (!record) {
				return;
			}

			const entry = ensureStats(record);
			entry.pending++;

			if (includeTests) {
				const item = {
					durationMs: 0,
					state: "pending",
					title: test.fullTitle(),
				};
				entry.tests.push(item);
				entry.testEntries.set(test, item);
			}
		});

		runner.on("fail", (runnable, error) => {
			const described = describeError(error);
			const title =
				typeof runnable.fullTitle === "function"
					? runnable.fullTitle()
					: String(runnable.title ?? "unknown");
			const record = recordFor(runnable);

			if (!record) {
				/** @type {Record<string, unknown>} */
				const failure = {
					message: described.message,
					title,
					type: runnable.type === "hook" ? "hook" : "test",
				};

				if (described.stack) {
					failure.stack = described.stack;
				}

				report.errors.push(
					`unattributed failure: ${title}: ${described.message}`,
				);
				return;
			}

			const entry = ensureStats(record);

			if (runnable.type === "test" && passedTests.has(runnable)) {
				// A test that passed and then failed in teardown is reported both ways.
				entry.passed = Math.max(0, entry.passed - 1);
				passedTests.delete(runnable);
			}

			entry.failed++;

			/** @type {Record<string, unknown>} */
			const failure = {
				message: described.message,
				title,
				type: runnable.type === "hook" ? "hook" : "test",
			};

			if (described.stack) {
				failure.stack = described.stack;
			}

			entry.failures.push(failure);

			if (includeTests && runnable.type === "test") {
				const item = entry.testEntries.get(runnable);

				if (item) {
					item.state = "failed";
					item.durationMs = runnable.duration ?? item.durationMs;
				} else {
					entry.tests.push({
						durationMs: runnable.duration ?? 0,
						state: "failed",
						title,
					});
				}
			}
		});
	});

	process.removeListener("uncaughtException", onUncaught);
	process.removeListener("unhandledRejection", onUnhandled);

	for (const { record } of applicable) {
		if (results.has(record.module)) {
			// A load error already has a result; keep it even if the partially
			// registered suite ran some tests.
			continue;
		}

		const entry = stats.get(record.module) ?? {
			durationMs: 0,
			failed: 0,
			failures: [],
			passed: 0,
			pending: 0,
			testEntries: new WeakMap(),
			tests: [],
		};

		/** @type {string} */
		let state;
		/** @type {string | null} */
		let reason = null;

		if (entry.failed > 0) {
			state = "failed";
		} else if (entry.passed + entry.pending === 0) {
			if (grep !== null) {
				state = "filtered";
				reason = `grep matched no tests in module (grep: ${grep})`;
			} else {
				state = "empty";
				entry.failures.push({
					message: "module registered no tests",
					title: record.module,
					type: "empty",
				});
			}
		} else if (entry.passed === 0 && entry.pending > 0) {
			state = "pending";
		} else {
			state = "passed";
		}

		results.set(
			record.module,
			makeModuleResult({
				durationMs: entry.durationMs,
				failed: entry.failed,
				failures: entry.failures,
				kind: record.kind,
				layer: record.layer,
				module: record.module,
				passed: entry.passed,
				pending: entry.pending,
				reason,
				state,
				tests: includeTests ? entry.tests : undefined,
			}),
		);
	}

	assemble();

	const failureMessages = new Set(
		report.modules.flatMap((module) =>
			module.failures.map((failure) => String(failure.message ?? "")),
		),
	);

	for (const unexpected of unexpectedErrors) {
		if (!failureMessages.has(unexpected.message)) {
			report.errors.push(`unexpected error: ${unexpected.message}`);
		}
	}

	for (const processError of processErrors) {
		if (!failureMessages.has(processError.message)) {
			report.errors.push(`${processError.kind}: ${processError.message}`);
		}
	}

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

	if (
		failureCount > 0 &&
		report.modules.every((module) => module.failed === 0)
	) {
		report.errors.push(
			`Mocha reported ${failureCount} failure(s) that were not attributed to a module`,
		);
	}

	finalizeReport(report);

	return { exitCode: report.ok ? 0 : 1, report };
}
