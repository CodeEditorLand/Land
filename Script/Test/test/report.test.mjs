import assert from "node:assert/strict";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { test } from "node:test";

import { runBrowserLane } from "../lanes/browser.mjs";
import { runElectronLane } from "../lanes/electron.mjs";
import {
	adaptWorkbenchModuleReport,
	buildExternalLaneReport,
} from "../lib/external.mjs";
import { checkNodeVersion, requiredNodeMajor } from "../lib/node-lane.mjs";
import {
	computeTotals,
	createReport,
	finalizeReport,
	makeModuleResult,
	REPORT_SCHEMA,
	writeReport,
} from "../lib/report.mjs";
import { REPO_ROOT } from "./helpers/fixture.mjs";

test("finalizeReport computes totals and ok for mixed module states", () => {
	const report = createReport({
		lane: "node",
		nodeVersion: "v26.15.1",
		packageIdentity: { name: "@codeeditorland/land", version: "0.0.1" },
		variant: "Full",
	});

	assert.equal(report.schema, REPORT_SCHEMA);
	assert.equal(report.variant, "Full");
	assert.deepEqual(report.package, {
		name: "@codeeditorland/land",
		version: "0.0.1",
	});
	assert.equal(report.nodeVersion, "v26.15.1");
	assert.equal(report.ok, false);

	report.modules = [
		makeModuleResult({
			layer: "common",
			module: "vs/base/test/common/a.test",
			passed: 3,
			pending: 1,
			state: "passed",
		}),
		makeModuleResult({
			layer: "browser",
			module: "vs/base/test/browser/b.test",
			reason: "layer browser",
			state: "not_applicable",
		}),
		makeModuleResult({
			layer: "node",
			module: "vs/base/test/node/c.test",
			reason: "grep matched no tests",
			state: "filtered",
		}),
	];

	const finalized = finalizeReport(report);

	assert.equal(finalized.ok, true);
	assert.deepEqual(finalized.totals, {
		emptyModules: 0,
		errorModules: 0,
		failed: 0,
		failedModules: 0,
		filteredModules: 1,
		missingModules: 0,
		modules: 3,
		notApplicable: 1,
		passed: 3,
		passedModules: 1,
		pending: 1,
		pendingModules: 0,
	});
});

test("finalizeReport fails on failing states, top-level errors, and unexpected empty runs", () => {
	const base = () => createReport({ lane: "node" });

	const failed = base();
	failed.modules = [
		makeModuleResult({
			failed: 1,
			module: "vs/base/test/common/a.test",
			passed: 1,
			state: "failed",
		}),
	];
	assert.equal(finalizeReport(failed).ok, false);

	const errored = base();
	errored.modules = [
		makeModuleResult({
			module: "vs/base/test/common/a.test",
			state: "error",
		}),
	];
	assert.equal(finalizeReport(errored).ok, false);

	const missing = base();
	missing.modules = [
		makeModuleResult({
			module: "vs/base/test/common/a.test",
			state: "missing",
		}),
	];
	assert.equal(finalizeReport(missing).ok, false);

	const empty = base();
	empty.modules = [
		makeModuleResult({
			module: "vs/base/test/common/a.test",
			state: "empty",
		}),
	];
	assert.equal(finalizeReport(empty).ok, false);

	const filteredOnly = base();
	filteredOnly.modules = [
		makeModuleResult({
			module: "vs/base/test/common/a.test",
			reason: "grep",
			state: "filtered",
		}),
	];
	filteredOnly.errors.push("grep matched no tests");
	assert.equal(finalizeReport(filteredOnly).ok, false);

	const expectedEmpty = base();
	expectedEmpty.modules = [
		makeModuleResult({
			module: "vs/base/test/browser/a.test",
			reason: "browser only",
			state: "not_applicable",
		}),
	];
	assert.equal(finalizeReport(expectedEmpty).ok, true);
	assert.equal(finalizeReport(expectedEmpty).totals.passed, 0);

	const withError = base();
	withError.modules = [
		makeModuleResult({
			module: "vs/base/test/common/a.test",
			passed: 1,
			state: "passed",
		}),
	];
	withError.errors.push("unexpected error");
	assert.equal(finalizeReport(withError).ok, false);
});

test("not_applicable modules require an explicit reason", () => {
	assert.throws(
		() =>
			makeModuleResult({
				module: "vs/base/test/browser/a.test",
				state: "not_applicable",
			}),
		/without a reason/,
	);
	assert.throws(
		() => makeModuleResult({ module: "x", state: "bogus" }),
		/unknown module state/,
	);
});

test("computeTotals counts module states and test outcomes separately", () => {
	const totals = computeTotals([
		makeModuleResult({ module: "a", pending: 2, state: "pending" }),
		makeModuleResult({
			failed: 2,
			module: "b",
			passed: 1,
			pending: 1,
			state: "failed",
		}),
		makeModuleResult({
			module: "c",
			reason: "host",
			state: "not_applicable",
		}),
		makeModuleResult({ module: "d", state: "missing" }),
	]);

	assert.equal(totals.modules, 4);
	assert.equal(totals.passed, 1);
	assert.equal(totals.failed, 2);
	assert.equal(totals.pending, 3);
	assert.equal(totals.notApplicable, 1);
	assert.equal(totals.pendingModules, 1);
	assert.equal(totals.failedModules, 1);
	assert.equal(totals.missingModules, 1);
});

test("adapts Sky workbench module reports into the shared report shape", () => {
	const passed = adaptWorkbenchModuleReport({
		duration_ms: 12,
		error: null,
		failed: 0,
		failures: [],
		filtered: 0,
		host: "workbench-iframe",
		layer: "common",
		module: "vs/base/test/common/strings.test",
		passed: 3,
		pending: 1,
		schema: 1,
		state: "passed",
	});

	assert.equal(passed.state, "passed");
	assert.equal(passed.passed, 3);
	assert.equal(passed.pending, 1);
	assert.equal(passed.durationMs, 12);
	assert.deepEqual(passed.failures, []);

	const failed = adaptWorkbenchModuleReport({
		duration_ms: 5,
		error: null,
		failed: 1,
		failures: [
			{
				full_title: "arrays fails",
				message: "boom",
				stack: "Error: boom\n    at x",
				suite: "arrays",
				title: "fails",
			},
			{
				full_title: "arrays (suiteTeardown)",
				message: "teardown boom",
				stack: "",
				suite: "arrays",
				title: "teardown",
			},
		],
		layer: "common",
		module: "vs/base/test/common/arrays.test",
		passed: 1,
		pending: 0,
		state: "failed",
	});

	assert.equal(failed.state, "failed");
	assert.equal(failed.failed, 1);
	assert.equal(failed.failures.length, 2);
	assert.equal(failed.failures[0].type, "test");
	assert.equal(failed.failures[0].title, "arrays fails");
	assert.equal(failed.failures[1].type, "hook");
	assert.equal(failed.failures[0].stack, "Error: boom\n    at x");

	const errored = adaptWorkbenchModuleReport({
		duration_ms: 0,
		error: "Cannot find module",
		failed: 0,
		failures: [],
		layer: "common",
		module: "vs/base/test/common/loadError.test",
		passed: 0,
		pending: 0,
		state: "errored",
	});

	assert.equal(errored.state, "error");
	assert.equal(errored.failures.length, 1);
	assert.equal(errored.failures[0].type, "load");
	assert.match(errored.failures[0].message, /Cannot find module/);

	const pendingOnly = adaptWorkbenchModuleReport({
		duration_ms: 1,
		failed: 0,
		failures: [],
		module: "vs/base/test/common/pending.test",
		passed: 0,
		pending: 2,
		state: "passed",
	});

	assert.equal(pendingOnly.state, "pending");

	const notApplicable = adaptWorkbenchModuleReport({
		failed: 0,
		failures: [],
		module: "vs/base/test/browser/dom.test",
		passed: 0,
		pending: 0,
		state: "not_applicable",
	});

	assert.equal(notApplicable.state, "not_applicable");
	assert.equal(typeof notApplicable.reason, "string");
});

test("buildExternalLaneReport merges host module reports and errors", () => {
	const report = buildExternalLaneReport({
		errors: ["host disconnected after module a"],
		lane: "browser",
		moduleReports: [
			{
				duration_ms: 4,
				failed: 0,
				failures: [],
				layer: "common",
				module: "vs/base/test/common/a.test",
				passed: 2,
				pending: 0,
				state: "passed",
			},
			{
				duration_ms: 3,
				failed: 1,
				failures: [{ full_title: "b fails", message: "nope" }],
				layer: "common",
				module: "vs/base/test/common/b.test",
				passed: 0,
				pending: 0,
				state: "failed",
			},
		],
		packageIdentity: { name: "land", version: "0.0.1" },
		variant: "Full",
	});

	assert.equal(report.schema, REPORT_SCHEMA);
	assert.equal(report.lane, "browser");
	assert.equal(report.ok, false);
	assert.equal(report.totals.modules, 2);
	assert.equal(report.totals.passed, 2);
	assert.equal(report.totals.failed, 1);
	assert.deepEqual(report.errors, ["host disconnected after module a"]);
	assert.equal(report.modules[1].failures[0].title, "b fails");
});

test("browser and electron lane stubs exit 3 with a clear not-wired error", () => {
	const browser = runBrowserLane({
		modules: ["vs/base/test/browser/dom.test"],
		variant: "Full",
	});

	assert.equal(browser.exitCode, 3);
	assert.equal(browser.report.lane, "browser");
	assert.equal(browser.report.ok, false);
	assert.match(browser.report.errors.join("\n"), /not wired/);
	assert.match(
		browser.report.errors.join("\n"),
		/Script\/Test\/lib\/external\.mjs/,
	);
	assert.deepEqual(browser.report.selection.modules, [
		"vs/base/test/browser/dom.test",
	]);

	const electron = runElectronLane({ variant: "Full" });

	assert.equal(electron.exitCode, 3);
	assert.equal(electron.report.lane, "electron");
	assert.equal(electron.report.ok, false);
	assert.match(electron.report.errors.join("\n"), /not wired/);
});

test("Node runtime gate refuses Node < 24 and accepts the host Node 26", () => {
	const old = checkNodeVersion("v22.20.0", 24);

	assert.equal(old.ok, false);
	assert.equal(old.major, 22);
	assert.match(
		old.message,
		/require a major node\.js version of 24 \(your version is: 22\)/,
	);
	assert.match(old.message, /refusing to bypass/);

	const host = checkNodeVersion(
		process.version,
		requiredNodeMajor(REPO_ROOT),
	);

	assert.equal(host.ok, true);
	assert.equal(requiredNodeMajor(REPO_ROOT), 24);
});

test("writeReport writes a stable JSON document and supports '-'", () => {
	const root = fs.mkdtempSync(path.join(os.tmpdir(), "land-test-report-"));

	try {
		const report = createReport({ lane: "node", variant: null });
		const target = path.join(root, "nested", "report.json");
		const written = writeReport(target, report);

		assert.equal(written.path, target);
		const parsed = JSON.parse(fs.readFileSync(target, "utf8"));
		assert.equal(parsed.schema, REPORT_SCHEMA);
		assert.equal(parsed.lane, "node");
		assert.deepEqual(Object.keys(parsed), [
			"errors",
			"generatedAt",
			"lane",
			"manifest",
			"modules",
			"nodeVersion",
			"ok",
			"package",
			"schema",
			"selection",
			"target",
			"totals",
			"variant",
			"warnings",
		]);

		const inline = writeReport("-", report);
		assert.equal(inline.path, "-");
		assert.equal(JSON.parse(inline.text).schema, REPORT_SCHEMA);
	} finally {
		fs.rmSync(root, { force: true, recursive: true });
	}
});
