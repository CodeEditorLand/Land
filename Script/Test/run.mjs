#!/usr/bin/env node
/**
 * # Script/Test/run.mjs: Land's repo-owned upstream test runner CLI
 *
 * Runs upstream VS Code tests staged by Rest (`LandTestMode=1`) against the
 * compiled tree with real Mocha, and emits a `land.test.report.v1` JSON
 * report. See Script/Test/README.md for the manifest and report contracts.
 *
 * Usage:
 *   node Script/Test/run.mjs --lane node --out <compiled out/vs or package Static/Application/vs>
 *     [--variant <name>] [--module <id>] [--grep <text>] [--json <path>]
 *     [--timeout <ms>] [--reporter <name|none>] [--include-tests]
 *
 * Exit codes: 0 ok; 1 test/run failure; 2 usage/manifest error; 3 lane host
 * adapter not wired (browser/electron stubs).
 */

import path from "node:path";
import { fileURLToPath } from "node:url";
import { runNodeLane } from "./lib/node-lane.mjs";
import { writeReport } from "./lib/report.mjs";
import { runBrowserLane } from "./lanes/browser.mjs";
import { runElectronLane } from "./lanes/electron.mjs";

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
]);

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
		grep: undefined,
		help: false,
		includeTests: false,
		json: undefined,
		lane: "node",
		modules: [],
		out: undefined,
		reporter: undefined,
		timeout: undefined,
		variant: undefined,
	};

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

	let result;

	try {
		if (lane === "node") {
			result = await runNodeLane({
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
