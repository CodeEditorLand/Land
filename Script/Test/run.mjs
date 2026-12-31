#!/usr/bin/env node
/**
 * # Script/Test/run.mjs: Land's repo-owned upstream test runner CLI
 *
 * Runs upstream VS Code tests staged by Rest (`LandTestMode=1`) against the
 * compiled tree with real Mocha, and emits a `land.test.report.v1` JSON
 * report. See Script/Test/README.md for the manifest and report contracts.
 *
 * Classification: test-harness mechanism (lane/browser/electron/report/eligibility
 * runners around the product). The manifest/report JSON shapes are external
 * harness wire contracts consumed by CI, not first-party Container rows; the
 * harness adds no maintained generator or product wrapper.
 *
 * Usage:
 *   node Script/Test/run.mjs --lane node --out <compiled out/vs or package Static/Application/vs>
 *     [--variant <name>] [--module <id>] [--grep <text>] [--json <path>]
 *     [--timeout <ms>] [--reporter <name|none>] [--include-tests]
 *     [--jobs <n>] [--shard <index>/<count>] [--node <path>]
 *     [--applicability-profile <path>] [--no-applicability]
 *
 * Node runtime: the node lane prefers the newest provisioned SideCar runtime
 * (`Element/SideCar/<triple>/NODE/<major>/node.exe|bin/node`, highest numeric
 * major) and re-executes itself under it once. `--node <path>` /
 * `LAND_TEST_NODE` override explicitly; `LAND_TEST_NO_SIDECAR=1` keeps the
 * current process runtime.
 *
 * Speed: `--jobs <n>` (1..32) fans the runnable Node modules out across n
 * bounded shard child processes and merges their reports; `--shard i/n` runs
 * one shard directly for a CI matrix.
 *
 * Exit codes: 0 ok; 1 test/run failure; 2 usage/manifest error; 3 lane host
 * adapter not wired (browser/electron stubs).
 */
import { spawn, spawnSync } from "node:child_process";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { fileURLToPath } from "node:url";

import { runBrowserLane } from "./lanes/browser.mjs";
import { runElectronLane } from "./lanes/electron.mjs";
import { loadManifest, resolveOut } from "./lib/manifest.mjs";
import { resolveNodeRuntime, runNodeLane } from "./lib/node-lane.mjs";
import {
	createReport,
	finalizeReport,
	mergeShardReports,
	writeReport,
} from "./lib/report.mjs";

const REPO_ROOT = path.resolve(
	fileURLToPath(new URL("../..", import.meta.url)),
);

const USAGE = `Usage:
  node Script/Test/run.mjs --lane <node|browser|electron> --out <compiled out/vs or package Static/Application/vs> [options]

Options:
  --lane <name>       node (real Mocha TDD; default), browser or electron (stubs until a host adapter is wired)
  --out <dir>         compiled out/vs or package Static/Application/vs (or the parent containing vs/land-test)
  --variant <name>    package variant identity recorded in the report (default: $LAND_TEST_VARIANT or null)
  --module <id>       run only this manifest module id; repeatable, comma-separated values allowed
  --grep <text>       only run tests whose full title matches (string or /regex/flags)
  --json <path>       write the report to <path>; '-' prints only the report to stdout
                      (default: Target/tmp/land-test/<lane>.report.json under the Land root)
  --timeout <ms>      Mocha test timeout in milliseconds (default: 5000, or 30000 in CI)
  --reporter <name>   Mocha console reporter for the node lane, or 'none' (default: spec)
  --include-tests     include per-test outcomes in each module entry (larger report)
  --jobs <n>          node lane: run n bounded shard child processes and merge (1..32; default 1)
  --shard <i>/<n>     node lane: run only shard i (0-based) of n directly (CI matrix)
  --node <path>       node executable for the node lane (default: newest SideCar runtime; env LAND_TEST_NODE)
  --applicability-profile <path>  declarative applicability profile (default Element/Rest/Test/Upstream/Applicability/land.json)
  --no-applicability  disable the post-run applicability overlay
  --help, -h          show this help

Exit codes: 0 ok; 1 test/run failure; 2 usage/manifest error; 3 lane host adapter not wired.`;

class UsageError extends Error {}

const VALUE_OPTIONS = new Map([
	["--lane", "lane"],
	["--out", "out"],
	["--variant", "variant"],
	["--module", "module"],
	["--grep", "grep"],
	["--json", "json"],
	["--timeout", "timeout"],
	["--reporter", "reporter"],
	["--jobs", "jobs"],
	["--shard", "shard"],
	["--node", "node"],
	["--applicability-profile", "applicabilityProfile"],
]);

const BOOLEAN_OPTIONS = new Map([
	["--include-tests", "includeTests"],
	["--no-applicability", "noApplicability"],
]);

const MAX_JOBS = 32;

/** @param {string} value */
function parsePositiveInteger(value, option, max = Number.MAX_SAFE_INTEGER) {
	const number = Number(value);

	if (
		typeof value !== "string" ||
		value.trim().length === 0 ||
		!Number.isInteger(number) ||
		number < 1 ||
		number > max
	) {
		throw new UsageError(
			`${option} must be an integer between 1 and ${max} (got ${JSON.stringify(value)})`,
		);
	}

	return number;
}

const LANE_ALIASES = new Map([
	["node", "node"],
	["browser", "browser"],
	["web", "browser"],
	["webview", "browser"],
	["webview2", "browser"],
	["electron", "electron"],
	["electron-oracle", "electron"],
	["oracle", "electron"],
]);

/**
 * @param {string[]} argv
 */
function parseArgs(argv) {
	const args = {
		applicabilityProfile: undefined,
		grep: undefined,
		help: false,
		includeTests: false,
		jobs: undefined,
		json: undefined,
		lane: "node",
		modules: [],
		noApplicability: false,
		node: undefined,
		out: undefined,
		reporter: undefined,
		shard: undefined,
		timeout: undefined,
		variant: undefined,
	};

	for (let index = 0; index < argv.length; index++) {
		const arg = argv[index];

		if (arg === "--help" || arg === "-h") {
			args.help = true;
			continue;
		}

		if (BOOLEAN_OPTIONS.has(arg)) {
			args[BOOLEAN_OPTIONS.get(arg)] = true;
			continue;
		}

		if (arg === "--") {
			throw new UsageError(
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

		const key = VALUE_OPTIONS.get(name);

		if (!key) {
			throw new UsageError(`unknown option ${name}`);
		}

		if (value === undefined) {
			if (index + 1 >= argv.length) {
				throw new UsageError(`option ${name} requires a value`);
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

/**
 * @param {ReturnType<typeof parseArgs>} args
 */
function validateArgs(args) {
	const lane = LANE_ALIASES.get(String(args.lane).trim().toLowerCase());

	if (!lane) {
		throw new UsageError(
			`unknown lane ${JSON.stringify(args.lane)} (expected node, browser or electron)`,
		);
	}

	args.lane = lane;

	if (typeof args.out !== "string" || args.out.trim().length === 0) {
		throw new UsageError(
			"--out is required (the compiled out/vs or package Static/Application/vs directory)",
		);
	}

	if (args.timeout !== undefined) {
		const timeout = Number(args.timeout);

		if (
			!Number.isFinite(timeout) ||
			timeout < 0 ||
			!Number.isInteger(timeout)
		) {
			throw new UsageError(
				`--timeout must be a non-negative integer number of milliseconds (got ${JSON.stringify(args.timeout)})`,
			);
		}

		args.timeout = timeout;
	}

	if (args.reporter !== undefined && typeof args.reporter !== "string") {
		throw new UsageError(
			"--reporter must be a Mocha reporter name or 'none'",
		);
	}

	args.jobs =
		args.jobs === undefined
			? 1
			: parsePositiveInteger(String(args.jobs), "--jobs", MAX_JOBS);
	args.shardIndex = 0;
	args.shardCount = 1;

	if (args.shard !== undefined) {
		const match = /^(\d+)\/(\d+)$/.exec(String(args.shard).trim());

		if (!match) {
			throw new UsageError(
				`--shard must be <index>/<count> (got ${JSON.stringify(args.shard)})`,
			);
		}

		const index = Number(match[1]);
		const count = parsePositiveInteger(match[2], "--shard count", MAX_JOBS);

		if (index < 0 || index >= count) {
			throw new UsageError(
				`--shard index must be between 0 and ${count - 1} (got ${index})`,
			);
		}

		args.shardIndex = index;
		args.shardCount = count;
	}

	// Parent orchestrator passes the shard assignment through the environment
	// so worker argv stays a normal single-shard invocation.
	if (process.env.LAND_TEST_SHARD_COUNT !== undefined) {
		const count = parsePositiveInteger(
			String(process.env.LAND_TEST_SHARD_COUNT),
			"LAND_TEST_SHARD_COUNT",
			MAX_JOBS,
		);
		const index = Number(process.env.LAND_TEST_SHARD_INDEX ?? "0");

		if (!Number.isInteger(index) || index < 0 || index >= count) {
			throw new UsageError(
				`LAND_TEST_SHARD_INDEX must be between 0 and ${count - 1}`,
			);
		}

		args.shardIndex = index;
		args.shardCount = count;
	}

	if (
		args.lane !== "node" &&
		(args.jobs > 1 || args.shardCount > 1 || args.node !== undefined)
	) {
		throw new UsageError(
			"--jobs, --shard and --node are only supported for the node lane",
		);
	}

	if (args.jobs > 1 && args.shard !== undefined) {
		throw new UsageError(
			"--jobs and --shard cannot be combined (use --jobs n to run and merge all shards, or --shard i/n for one slice)",
		);
	}
}

/**
 * Resolve a real path without throwing for a missing executable.
 *
 * @param {string} value
 */
function safeRealpath(value) {
	try {
		return fs.realpathSync.native(value).toLowerCase();
	} catch {
		return path.resolve(value).toLowerCase();
	}
}

/**
 * Run the node lane once, re-executing under the resolved SideCar/explicit
 * Node runtime when it differs from the current process.
 *
 * @param {any} args
 * @param {string} runtimeExecutable
 */
function reexecUnderRuntime(args, runtimeExecutable) {
	if (process.env.LAND_TEST_REEXEC === "1") {
		return false;
	}

	if (safeRealpath(runtimeExecutable) === safeRealpath(process.execPath)) {
		return false;
	}

	const child = spawnSync(
		runtimeExecutable,
		[fileURLToPath(import.meta.url), ...process.argv.slice(2)],
		{
			env: {
				...process.env,
				LAND_TEST_NODE_SOURCE: args.runtimeSource ?? "sidecar",
				LAND_TEST_REEXEC: "1",
			},
			stdio: "inherit",
		},
	);

	if (child.error) {
		console.error(
			`land-test: cannot launch node runtime ${runtimeExecutable}: ${child.error.message}`,
		);
		process.exitCode = 1;
		return true;
	}

	process.exit(child.status ?? 1);
}

/**
 * Build the argv/env for one shard worker.
 *
 * @param {any} args
 * @param {{ index: number, count: number, reportPath: string, reporter: string, timeout: number, variant: string | null }} shard
 */
function workerInvocation(args, shard) {
	const argv = [
		fileURLToPath(import.meta.url),
		"--lane",
		"node",
		"--out",
		args.out,
		"--json",
		shard.reportPath,
		"--reporter",
		shard.reporter,
		"--timeout",
		String(shard.timeout),
	];

	if (shard.variant !== null && shard.variant !== undefined) {
		argv.push("--variant", shard.variant);
	}

	for (const moduleFilter of args.modules ?? []) {
		argv.push("--module", moduleFilter);
	}

	if (args.grep !== undefined) {
		argv.push("--grep", args.grep);
	}

	if (args.includeTests) {
		argv.push("--include-tests");
	}

	if (args.applicabilityProfile !== undefined) {
		argv.push("--applicability-profile", args.applicabilityProfile);
	}

	if (args.noApplicability) {
		argv.push("--no-applicability");
	}

	return argv;
}

/**
 * Bounded shard fan-out: spawn at most `jobs` children (one per shard), await
 * all, then merge in shard-index order. Temp reports live under the OS temp
 * dir and are removed in `finally`.
 *
 * @param {any} args
 * @param {{ executable: string, source: string }} runtime
 * @param {{ timeout: number, reporter: string, variant: string | null, cwd: string }} options
 */
async function runNodeShards(args, runtime, options) {
	const jobs = args.jobs;
	const tempRoot = fs.mkdtempSync(
		path.join(os.tmpdir(), "land-test-shards-"),
	);

	try {
		const outcomes = await Promise.all(
			Array.from({ length: jobs }, (_unused, index) => {
				const reportPath = path.join(
					tempRoot,
					`shard-${index}.report.json`,
				);
				const argv = workerInvocation(args, {
					count: jobs,
					index,
					reportPath,
					reporter: options.reporter,
					timeout: options.timeout,
					variant: options.variant,
				});

				return new Promise((resolve) => {
					/** @type {import("node:child_process").ChildProcess} */
					let child;

					try {
						child = spawn(runtime.executable, argv, {
							cwd: options.cwd,
							env: {
								...process.env,
								LAND_TEST_NODE_SOURCE: runtime.source,
								LAND_TEST_REEXEC: "1",
								LAND_TEST_SHARD_COUNT: String(jobs),
								LAND_TEST_SHARD_INDEX: String(index),
							},
							stdio: "inherit",
						});
					} catch (error) {
						resolve({
							error:
								error instanceof Error
									? error.message
									: String(error),
							index,
							reportPath,
							status: null,
						});
						return;
					}

					child.once("error", (error) => {
						resolve({
							error: error.message,
							index,
							reportPath,
							status: null,
						});
					});
					child.once("exit", (status, signal) => {
						resolve({
							error: signal ? `signal ${signal}` : null,
							index,
							reportPath,
							status,
						});
					});
				});
			}),
		);

		/** @type {Array<Record<string, any>>} */
		const reports = [];
		/** @type {string[]} */
		const failures = [];

		for (const outcome of outcomes) {
			let report = null;

			try {
				report = JSON.parse(
					fs.readFileSync(outcome.reportPath, "utf8"),
				);
			} catch {
				report = null;
			}

			if (report && typeof report === "object") {
				reports.push(report);
			} else {
				failures.push(
					`shard ${outcome.index}/${jobs} produced no report${outcome.error ? `: ${outcome.error}` : outcome.status !== null ? ` (exit ${outcome.status})` : ""}`,
				);
			}
		}

		if (reports.length === 0) {
			const report = createReport({
				lane: "node",
				selection: { grep: args.grep ?? null, modules: null },
				variant: options.variant,
			});
			report.errors.push(...failures);
			finalizeReport(report);
			return {
				exitCode: 1,
				report,
				workerStatuses: outcomes.map((o) => o.status),
			};
		}

		const merged = mergeShardReports(reports, { grep: args.grep ?? null });
		merged.errors.push(
			...failures.filter((line) => !merged.errors.includes(line)),
		);

		// Restore canonical manifest module order (the parent reads the
		// manifest once; workers read the same immutable file).
		try {
			const resolved = resolveOut(args.out, options.cwd);
			const manifest = loadManifest(resolved.manifestPath);
			const rank = new Map(
				manifest.modules.map((record, index) => [record.module, index]),
			);
			merged.modules.sort(
				(left, right) =>
					(rank.get(left?.module) ?? Number.MAX_SAFE_INTEGER) -
					(rank.get(right?.module) ?? Number.MAX_SAFE_INTEGER),
			);
		} catch {
			// The merged report already carries the manifest error from workers.
		}

		const allManifestErrors = outcomes.every(
			(outcome) => outcome.status === 2,
		);
		return {
			exitCode: merged.ok ? 0 : allManifestErrors ? 2 : 1,
			report: merged,
			workerStatuses: outcomes.map((o) => o.status),
		};
	} finally {
		try {
			fs.rmSync(tempRoot, {
				force: true,
				maxRetries: 10,
				recursive: true,
				retryDelay: 125,
			});
		} catch (error) {
			// A locked shard scratch directory must not discard the merged report.
			process.stderr.write(
				`land-test: warning: could not remove shard scratch ${tempRoot}: ${error?.message ?? error}\n`,
			);
		}
	}
}

async function main() {
	let args;

	try {
		args = parseArgs(process.argv.slice(2));
	} catch (error) {
		console.error(`land-test: ${error.message}`);
		console.error(USAGE);
		process.exitCode = 2;
		return;
	}

	if (args.help) {
		console.log(USAGE);
		return;
	}

	try {
		validateArgs(args);
	} catch (error) {
		console.error(`land-test: ${error.message}`);
		console.error(USAGE);
		process.exitCode = 2;
		return;
	}

	const lane = args.lane;
	const ci = Boolean(
		process.env.BUILD_ARTIFACTSTAGINGDIRECTORY ||
		process.env.GITHUB_WORKSPACE,
	);
	const timeout = args.timeout ?? (ci ? 30000 : 5000);
	const jsonPath =
		args.json ??
		path.join(
			REPO_ROOT,
			"Target",
			"tmp",
			"land-test",
			`${lane}.report.json`,
		);
	const reporter = args.reporter ?? (jsonPath === "-" ? "none" : "spec");
	const variant = args.variant ?? process.env.LAND_TEST_VARIANT ?? null;
	const nodeRuntime = resolveNodeRuntime(REPO_ROOT, {
		executable:
			typeof args.node === "string" && args.node.trim().length > 0
				? path.resolve(process.cwd(), args.node)
				: undefined,
	});

	if (
		lane === "node" &&
		nodeRuntime.source === "explicit" &&
		!nodeRuntime.exists
	) {
		console.error(
			`land-test: node executable not found: ${nodeRuntime.executable} (from --node/LAND_TEST_NODE)`,
		);
		process.exitCode = 2;
		return;
	}

	// Single-process node lane: re-exec once under the newest SideCar (or
	// explicit) runtime so the report's nodeVersion is the runtime that
	// actually executed the tests. Parallel fan-out launches workers directly.
	if (
		lane === "node" &&
		args.jobs === 1 &&
		nodeRuntime.source !== "process" &&
		reexecUnderRuntime(
			{ ...args, runtimeSource: nodeRuntime.source },
			nodeRuntime.executable,
		)
	) {
		return;
	}

	let result;

	try {
		if (lane === "node") {
			if (args.jobs > 1) {
				result = await runNodeShards(
					args,
					{
						executable: nodeRuntime.executable,
						source:
							nodeRuntime.source === "process"
								? "process"
								: nodeRuntime.source,
					},
					{ cwd: process.cwd(), reporter, timeout, variant },
				);
			} else {
				const effectiveRuntime = {
					executable:
						process.env.LAND_TEST_REEXEC === "1"
							? process.execPath
							: nodeRuntime.executable,
					major:
						process.env.LAND_TEST_REEXEC === "1"
							? Number(/^v?(\d+)/.exec(process.version)?.[1]) ||
								null
							: nodeRuntime.major,
					source:
						process.env.LAND_TEST_REEXEC === "1"
							? (process.env.LAND_TEST_NODE_SOURCE ??
								nodeRuntime.source)
							: nodeRuntime.source,
					triple: nodeRuntime.triple,
					version:
						process.env.LAND_TEST_REEXEC === "1"
							? process.version
							: nodeRuntime.version,
				};
				result = await runNodeLane({
					applicability: !args.noApplicability,
					applicabilityProfilePath: args.applicabilityProfile,
					cwd: process.cwd(),
					grep: args.grep ?? null,
					includeTests: args.includeTests,
					modules: args.modules,
					nodeRuntime: effectiveRuntime,
					out: args.out,
					repoRoot: REPO_ROOT,
					reporter,
					shardCount: args.shardCount,
					shardIndex: args.shardIndex,
					timeout,
					variant,
				});
			}
		} else if (lane === "browser") {
			result = await runBrowserLane({
				cwd: process.cwd(),
				grep: args.grep ?? null,
				includeTests: args.includeTests,
				modules: args.modules,
				out: args.out,
				repoRoot: REPO_ROOT,
				reporter,
				timeout,
				variant,
			});
		} else {
			result = runElectronLane({
				grep: args.grep ?? null,
				modules: args.modules,
				variant,
			});
		}
	} catch (error) {
		console.error(
			`land-test: unexpected ${lane} lane failure: ${error instanceof Error ? error.stack : String(error)}`,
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
			`land-test: cannot write report ${jsonPath}: ${error instanceof Error ? error.message : String(error)}`,
		);
		process.exitCode = 1;
		return;
	}

	if (jsonPath === "-") {
		process.stdout.write(written.text);
	} else {
		console.log(
			`land-test[${lane}] ${report.ok ? "ok" : "FAILED"} passed=${report.totals.passed} failed=${report.totals.failed} pending=${report.totals.pending} notApplicable=${report.totals.notApplicable} modules=${report.totals.modules} report=${written.path}`,
		);
	}

	for (const error of report.errors) {
		console.error(`land-test[${lane}] error: ${error}`);
	}

	process.exitCode = exitCode;

	if (lane === "node") {
		// Upstream runs Mocha with --exit. Programmatic Mocha does not force
		// exit; set exitCode and give stdout a moment to flush, then force exit
		// if a product module left handles open.
		const timer = setTimeout(() => process.exit(exitCode), 1000);
		timer.unref();
	}
}

await main();
