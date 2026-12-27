import assert from "node:assert/strict";
import fs from "node:fs";
import { test } from "node:test";
import { resolveNodeRuntime } from "../lib/node-lane.mjs";
import { makeFixture, runCli, SOURCES } from "./helpers/fixture.mjs";
import { REPO_ROOT } from "./helpers/fixture.mjs";

/**
 * @param {ReturnType<typeof makeFixture>} fixture
 * @param {string[]} [extra]
 */
function runNode(fixture, extra = []) {
	return runCli(fixture, [
		"--lane",
		"node",
		"--out",
		fixture.vsDir,
		"--json",
		fixture.reportPath,
		"--reporter",
		"none",
		...extra,
	]);
}

/**
 * @param {string} moduleID
 * @param {string} [layer]
 * @param {Record<string, unknown>} [extra]
 */
function mod(moduleID, layer = "common", extra = {}) {
	return { module: moduleID, layer, kind: "test", ...extra };
}

test("node lane: passes, skips pending tests, installs upstream globals, and emits the report schema", (t) => {
	const fixture = makeFixture({
		files: {
			"vs/base/test/common/globals.test": SOURCES.globals,
			"vs/base/test/common/pass.test": SOURCES.pass,
			"vs/base/test/common/pending.test": SOURCES.pending,
		},
		modules: [
			mod("vs/base/test/common/pass.test"),
			mod("vs/base/test/common/pending.test"),
			mod("vs/base/test/common/globals.test"),
		],
	});
	t.after(() => fixture.cleanup());

	const result = runNode(fixture, ["--variant", "Full"]);

	assert.equal(result.status, 0, result.stderr);
	assert.equal(result.signal, null);
	assert.ok(result.report, result.stderr);
	assert.equal(result.report.schema, "land.test.report.v1");
	assert.ok(!Number.isNaN(Date.parse(result.report.generatedAt)));
	assert.equal(result.report.lane, "node");
	assert.equal(result.report.variant, "Full");
	assert.deepEqual(result.report.package, {
		name: "land-test-fixture",
		version: "1.0.0",
	});
	const runtime = resolveNodeRuntime(REPO_ROOT);
	const expectedNodeVersion =
		runtime.source === "sidecar" && runtime.version
			? runtime.version
			: process.version;

	assert.equal(result.report.nodeVersion, expectedNodeVersion);
	assert.equal(result.report.nodeRuntime.source, runtime.source);
	assert.equal(result.report.nodeRuntime.version, expectedNodeVersion);
	assert.equal(result.report.mochaVersion, "10.8.2");
	assert.equal(result.report.ok, true);
	assert.deepEqual(result.report.errors, []);
	assert.deepEqual(result.report.warnings, []);
	assert.equal(result.report.manifest.schema, 1);
	assert.equal(result.report.manifest.moduleCount, 3);
	assert.deepEqual(result.report.selection, { grep: null, modules: null });
	assert.equal(
		result.report.target.manifest,
		fixture.manifestPath.replace(/\\/g, "/"),
	);

	assert.equal(result.report.totals.modules, 3);
	assert.equal(result.report.totals.passed, 3);
	assert.equal(result.report.totals.failed, 0);
	assert.equal(result.report.totals.pending, 3);
	assert.equal(result.report.totals.notApplicable, 0);
	assert.equal(result.report.totals.passedModules, 2);
	assert.equal(result.report.totals.pendingModules, 1);

	const byModule = Object.fromEntries(
		result.report.modules.map((module) => [module.module, module]),
	);
	assert.equal(byModule["vs/base/test/common/pass.test"].state, "passed");
	assert.equal(byModule["vs/base/test/common/pass.test"].passed, 2);
	assert.deepEqual(byModule["vs/base/test/common/pass.test"].failures, []);
	assert.equal(byModule["vs/base/test/common/pending.test"].state, "pending");
	assert.equal(byModule["vs/base/test/common/pending.test"].pending, 3);
	assert.equal(byModule["vs/base/test/common/globals.test"].state, "passed");
	assert.equal(byModule["vs/base/test/common/globals.test"].passed, 1);
	assert.match(
		result.stdout,
		/land-test\[node\] ok passed=3 failed=0 pending=3 notApplicable=0 modules=3/,
	);
});

test("node lane: failing tests and failing hooks fail the run with per-test failure details", (t) => {
	const fixture = makeFixture({
		files: {
			"vs/base/test/common/fail.test": SOURCES.fail,
			"vs/base/test/common/hookFailure.test": SOURCES.hookFailure,
			"vs/base/test/common/pass.test": SOURCES.pass,
		},
		modules: [
			mod("vs/base/test/common/fail.test"),
			mod("vs/base/test/common/hookFailure.test"),
			mod("vs/base/test/common/pass.test"),
		],
	});
	t.after(() => fixture.cleanup());

	const result = runNode(fixture, ["--include-tests"]);

	assert.equal(result.status, 1, result.stderr);
	assert.ok(result.report);
	assert.equal(result.report.ok, false);
	assert.equal(result.report.totals.passed, 3);
	assert.equal(result.report.totals.failed, 2);
	assert.equal(result.report.totals.failedModules, 2);
	assert.equal(result.report.totals.passedModules, 1);

	const byModule = Object.fromEntries(
		result.report.modules.map((module) => [module.module, module]),
	);
	const failed = byModule["vs/base/test/common/fail.test"];

	assert.equal(failed.state, "failed");
	assert.equal(failed.passed, 1);
	assert.equal(failed.failed, 1);
	assert.equal(failed.failures.length, 1);
	assert.equal(failed.failures[0].type, "test");
	assert.match(failed.failures[0].title, /fails as expected/);
	assert.match(failed.failures[0].message, /one is not two/);
	assert.equal(typeof failed.failures[0].stack, "string");
	assert.deepEqual(
		failed.tests.map((entry) => [entry.title, entry.state]),
		[
			["fail suite passes before failure", "passed"],
			["fail suite fails as expected", "failed"],
		],
	);

	const hookFailed = byModule["vs/base/test/common/hookFailure.test"];

	assert.equal(hookFailed.state, "failed");
	assert.equal(hookFailed.failed, 1);
	assert.equal(hookFailed.failures[0].type, "hook");
	assert.match(hookFailed.failures[0].title, /hook failure suite/);
	assert.match(hookFailed.failures[0].message, /hook boom/);

	assert.equal(byModule["vs/base/test/common/pass.test"].state, "passed");
	assert.match(result.stdout, /land-test\[node\] FAILED/);
});

test("node lane: load errors and missing compiled modules are failures, not passes", (t) => {
	const fixture = makeFixture({
		files: {
			"vs/base/test/common/loadError.test": SOURCES.loadError,
			"vs/base/test/common/pass.test": SOURCES.pass,
		},
		modules: [
			mod("vs/base/test/common/loadError.test"),
			mod("vs/base/test/common/missing.test"),
			mod("vs/base/test/common/pass.test"),
		],
	});
	t.after(() => fixture.cleanup());

	const result = runNode(fixture);

	assert.equal(result.status, 1, result.stderr);
	assert.ok(result.report);
	assert.equal(result.report.ok, false);
	assert.equal(result.report.totals.passed, 2);
	assert.equal(result.report.totals.errorModules, 1);
	assert.equal(result.report.totals.missingModules, 1);
	assert.equal(result.report.totals.modules, 3);

	const byModule = Object.fromEntries(
		result.report.modules.map((module) => [module.module, module]),
	);
	const loadError = byModule["vs/base/test/common/loadError.test"];

	assert.equal(loadError.state, "error");
	assert.equal(loadError.failures.length, 1);
	assert.equal(loadError.failures[0].type, "load");
	assert.match(loadError.failures[0].message, /fixture load boom/);

	const missing = byModule["vs/base/test/common/missing.test"];

	assert.equal(missing.state, "missing");
	assert.equal(missing.failures[0].type, "missing");
	assert.match(missing.failures[0].message, /compiled module not found/);
	assert.match(missing.failures[0].message, /missing\.test\.js/);

	assert.equal(byModule["vs/base/test/common/pass.test"].state, "passed");
});

test("node lane: grep filters tests, marks modules filtered, and fails when nothing matches", (t) => {
	const fixture = makeFixture({
		files: {
			"vs/base/test/common/grep.test": SOURCES.grep,
			"vs/base/test/common/pass.test": SOURCES.pass,
		},
		modules: [
			mod("vs/base/test/common/grep.test"),
			mod("vs/base/test/common/pass.test"),
		],
	});
	t.after(() => fixture.cleanup());

	const matched = runNode(fixture, ["--grep", "needle"]);

	assert.equal(matched.status, 0, matched.stderr);
	assert.ok(matched.report);
	assert.equal(matched.report.ok, true);
	assert.equal(matched.report.selection.grep, "needle");
	assert.equal(matched.report.totals.passed, 1);
	assert.equal(matched.report.totals.failed, 0);
	assert.equal(matched.report.totals.filteredModules, 1);

	const matchedByModule = Object.fromEntries(
		matched.report.modules.map((module) => [module.module, module]),
	);

	assert.equal(
		matchedByModule["vs/base/test/common/grep.test"].state,
		"passed",
	);
	assert.equal(matchedByModule["vs/base/test/common/grep.test"].passed, 1);
	assert.equal(
		matchedByModule["vs/base/test/common/pass.test"].state,
		"filtered",
	);
	assert.match(
		matchedByModule["vs/base/test/common/pass.test"].reason,
		/grep matched no tests/,
	);

	const regexLiteral = runNode(fixture, ["--grep=/needle|other/"]);

	assert.equal(regexLiteral.status, 0, regexLiteral.stderr);
	assert.equal(regexLiteral.report.totals.passed, 2);

	const none = runNode(fixture, ["--grep", "no-such-test-xyz"]);

	assert.equal(none.status, 1, none.stderr);
	assert.ok(none.report);
	assert.equal(none.report.ok, false);
	assert.equal(none.report.totals.passed, 0);
	assert.equal(none.report.totals.failed, 0);
	assert.equal(none.report.totals.filteredModules, 2);
	assert.ok(
		none.report.modules.every((module) => module.state === "filtered"),
	);
	assert.match(
		none.report.errors.join("\n"),
		/grep "no-such-test-xyz" matched no tests/,
	);
});

test("node lane: module filters select only the named manifest modules and fail on unknown ids", (t) => {
	const fixture = makeFixture({
		files: {
			"vs/base/test/common/grep.test": SOURCES.grep,
			"vs/base/test/common/pass.test": SOURCES.pass,
		},
		modules: [
			mod("vs/base/test/common/pass.test"),
			mod("vs/base/test/common/grep.test"),
			mod("vs/base/test/browser/browserOnly.test", "browser"),
		],
	});
	t.after(() => fixture.cleanup());

	const one = runNode(fixture, ["--module", "vs/base/test/common/pass.test"]);

	assert.equal(one.status, 0, one.stderr);
	assert.ok(one.report);
	assert.equal(one.report.ok, true);
	assert.equal(one.report.totals.modules, 1);
	assert.equal(one.report.totals.passed, 2);
	assert.deepEqual(
		one.report.modules.map((module) => module.module),
		["vs/base/test/common/pass.test"],
	);
	assert.deepEqual(one.report.selection.modules, [
		"vs/base/test/common/pass.test",
	]);

	const comma = runNode(fixture, [
		"--module",
		"vs/base/test/common/pass.test,vs/base/test/common/grep.test",
	]);

	assert.equal(comma.status, 0, comma.stderr);
	assert.equal(comma.report.totals.modules, 2);
	assert.equal(comma.report.totals.passed, 4);

	const repeated = runNode(fixture, [
		"--module",
		"vs/base/test/common/pass.test",
		"--module",
		"vs/base/test/common/grep.test",
	]);

	assert.equal(repeated.status, 0, repeated.stderr);
	assert.equal(repeated.report.totals.modules, 2);

	const unknown = runNode(fixture, [
		"--module",
		"vs/base/test/common/nope.test",
	]);

	assert.equal(unknown.status, 1, unknown.stderr);
	assert.ok(unknown.report);
	assert.equal(unknown.report.ok, false);
	assert.equal(unknown.report.totals.modules, 1);
	assert.equal(unknown.report.totals.missingModules, 1);
	assert.equal(
		unknown.report.modules[0].module,
		"vs/base/test/common/nope.test",
	);
	assert.equal(unknown.report.modules[0].state, "missing");
	assert.equal(unknown.report.modules[0].failures[0].type, "missing");
	assert.match(
		unknown.report.modules[0].failures[0].message,
		/module not found in manifest/,
	);
});

test("node lane: host-inapplicable modules are not_applicable with reasons and are never loaded", (t) => {
	const fixture = makeFixture({
		files: {
			"vs/base/test/browser/browserOnly.test":
				'throw new Error("browser module must not be loaded by the node lane");',
			"vs/base/test/common/explicitBrowser.test":
				'throw new Error("host-ineligible module must not be loaded");',
			"vs/base/test/common/pass.test": SOURCES.pass,
			"vs/base/test/electron-browser/electronOnly.test":
				'throw new Error("electron module must not be loaded by the node lane");',
			"vs/platform/environment/test/node/nativeModules.test":
				'throw new Error("native module test must not be loaded");',
		},
		modules: [
			mod("vs/base/test/common/pass.test"),
			mod("vs/base/test/browser/browserOnly.test", "browser"),
			mod("vs/base/test/electron-browser/electronOnly.test", "electron"),
			mod("vs/platform/environment/test/node/nativeModules.test", "node"),
			mod("vs/base/test/common/explicitBrowser.test", "common", {
				hosts: ["browser"],
			}),
		],
	});
	t.after(() => fixture.cleanup());

	const result = runNode(fixture);

	assert.equal(result.status, 0, result.stderr);
	assert.ok(result.report);
	assert.equal(result.report.ok, true);
	assert.equal(result.report.totals.passed, 2);
	assert.equal(result.report.totals.failed, 0);
	assert.equal(result.report.totals.notApplicable, 4);
	assert.equal(result.report.totals.modules, 5);
	assert.equal(result.report.totals.passedModules, 1);

	const byModule = Object.fromEntries(
		result.report.modules.map((module) => [module.module, module]),
	);

	for (const [moduleID, pattern] of [
		["vs/base/test/browser/browserOnly.test", /layer "browser"/],
		["vs/base/test/electron-browser/electronOnly.test", /layer "electron"/],
		[
			"vs/platform/environment/test/node/nativeModules.test",
			/nativeModules\.test\.js/,
		],
		[
			"vs/base/test/common/explicitBrowser.test",
			/host eligibility excludes the node lane/,
		],
	]) {
		const entry = byModule[moduleID];

		assert.equal(entry.state, "not_applicable", moduleID);
		assert.match(entry.reason, pattern, moduleID);
		assert.equal(entry.passed, 0, moduleID);
		assert.equal(entry.failed, 0, moduleID);
		assert.deepEqual(entry.failures, [], moduleID);
	}
});

test("node lane: a manifest with only host-inapplicable modules is an expected empty run", (t) => {
	const fixture = makeFixture({
		files: {
			"vs/base/test/browser/browserOnly.test":
				'throw new Error("must not load");',
		},
		modules: [mod("vs/base/test/browser/browserOnly.test", "browser")],
	});
	t.after(() => fixture.cleanup());

	const result = runNode(fixture);

	assert.equal(result.status, 0, result.stderr);
	assert.ok(result.report);
	assert.equal(result.report.ok, true);
	assert.equal(result.report.totals.passed, 0);
	assert.equal(result.report.totals.failed, 0);
	assert.equal(result.report.totals.notApplicable, 1);
	assert.equal(result.report.totals.modules, 1);
	assert.equal(result.report.modules[0].state, "not_applicable");
	assert.deepEqual(result.report.errors, []);
});

test("node lane: tolerates schema-2 id/hosts fields and string module entries end to end", (t) => {
	const fixture = makeFixture({
		files: {
			"vs/base/test/common/explicitBrowser.test":
				'throw new Error("must not load");',
			"vs/base/test/common/pass.test": SOURCES.pass,
			"vs/base/test/node/nodeOnly.test": `import assert from "node:assert/strict";

suite("node-only fixture", () => {
	test("runs on the node lane", () => assert.ok(true));
});
`,
		},
		manifestText: `${JSON.stringify(
			{
				generator: "future Rest Test::Stage",
				modules: [
					{
						host: {
							browser: false,
							electron: true,
							electronOnly: false,
							node: true,
						},
						id: "vs/base/test/common/pass.test",
						kind: "test",
						layer: "common",
					},
					{
						host: {
							browser: true,
							electron: true,
							electronOnly: false,
							node: false,
						},
						id: "vs/base/test/common/explicitBrowser.test",
						kind: "test",
						layer: "common",
					},
					"vs/base/test/node/nodeOnly.test",
				],
				roots: ["vs/base/test/common", "vs/base/test/node"],
				schema: "land.test.manifest.v2",
			},
			null,
			2,
		)}\n`,
	});
	t.after(() => fixture.cleanup());

	const result = runNode(fixture);

	assert.equal(result.status, 0, result.stderr);
	assert.ok(result.report);
	assert.equal(result.report.ok, true);
	assert.equal(result.report.manifest.schema, 2);
	assert.equal(result.report.manifest.moduleCount, 3);
	assert.equal(result.report.totals.passed, 3);
	assert.equal(result.report.totals.notApplicable, 1);
	assert.equal(result.report.totals.modules, 3);

	const byModule = Object.fromEntries(
		result.report.modules.map((module) => [module.module, module]),
	);

	assert.equal(byModule["vs/base/test/common/pass.test"].state, "passed");
	assert.equal(
		byModule["vs/base/test/common/explicitBrowser.test"].state,
		"not_applicable",
	);
	assert.match(
		byModule["vs/base/test/common/explicitBrowser.test"].reason,
		/host eligibility excludes the node lane/,
	);
	assert.equal(byModule["vs/base/test/node/nodeOnly.test"].state, "passed");
});

test("node lane: a module with no tests is an unexpected empty run", (t) => {
	const fixture = makeFixture({
		files: { "vs/base/test/common/empty.test": "// registers no tests\n" },
		modules: [mod("vs/base/test/common/empty.test")],
	});
	t.after(() => fixture.cleanup());

	const result = runNode(fixture);

	assert.equal(result.status, 1, result.stderr);
	assert.ok(result.report);
	assert.equal(result.report.ok, false);
	assert.equal(result.report.modules[0].state, "empty");
	assert.equal(result.report.modules[0].failures[0].type, "empty");
	assert.match(
		result.report.modules[0].failures[0].message,
		/registered no tests/,
	);
	assert.equal(result.report.totals.emptyModules, 1);
});

test("node lane: missing and malformed manifests exit 2 with a report", (t) => {
	const fixture = makeFixture({
		manifestText: "{ not valid json",
		modules: [],
	});
	t.after(() => fixture.cleanup());

	const malformed = runNode(fixture);

	assert.equal(malformed.status, 2, malformed.stderr);
	assert.ok(malformed.report);
	assert.equal(malformed.report.ok, false);
	assert.match(malformed.report.errors.join("\n"), /manifest parse/);

	const missing = runCli(fixture, [
		"--lane",
		"node",
		"--out",
		fixture.root + "-does-not-exist",
		"--json",
		fixture.reportPath,
		"--reporter",
		"none",
	]);

	assert.equal(missing.status, 2, missing.stderr);
	assert.ok(missing.report);
	assert.equal(missing.report.ok, false);
	assert.match(missing.report.errors.join("\n"), /test manifest not found/);
	assert.equal(missing.report.lane, "node");
});

test("node lane: --json - prints only the JSON report", (t) => {
	const fixture = makeFixture({
		files: { "vs/base/test/common/pass.test": SOURCES.pass },
		modules: [mod("vs/base/test/common/pass.test")],
	});
	t.after(() => fixture.cleanup());

	const result = runCli(fixture, [
		"--lane",
		"node",
		"--out",
		fixture.vsDir,
		"--json",
		"-",
	]);

	assert.equal(result.status, 0, result.stderr);
	const report = JSON.parse(result.stdout);

	assert.equal(report.schema, "land.test.report.v1");
	assert.equal(report.ok, true);
	assert.equal(report.totals.passed, 2);
	assert.doesNotMatch(result.stdout, /land-test\[node\] ok/);
});

test("node lane: invalid grep and CLI usage errors fail clearly", (t) => {
	const fixture = makeFixture({
		files: { "vs/base/test/common/pass.test": SOURCES.pass },
		modules: [mod("vs/base/test/common/pass.test")],
	});
	t.after(() => fixture.cleanup());

	const invalidGrep = runNode(fixture, ["--grep", "["]);

	assert.equal(invalidGrep.status, 2, invalidGrep.stderr);
	assert.ok(invalidGrep.report);
	assert.equal(invalidGrep.report.ok, false);
	assert.match(
		invalidGrep.report.errors.join("\n"),
		/cannot configure Mocha/,
	);

	const unknownOption = runCli(fixture, ["--lane", "node", "--bogus"]);

	assert.equal(unknownOption.status, 2);
	assert.match(unknownOption.stderr, /unknown option --bogus/);

	const missingOut = runCli(fixture, ["--lane", "node"]);

	assert.equal(missingOut.status, 2);
	assert.match(missingOut.stderr, /--out is required/);
});

test("browser lane rejects an empty manifest and electron lane remains gated", (t) => {
	const fixture = makeFixture({ modules: [] });
	t.after(() => fixture.cleanup());

	const browser = runCli(fixture, [
		"--lane",
		"browser",
		"--out",
		fixture.vsDir,
		"--json",
		fixture.reportPath,
		"--variant",
		"Full",
	]);

	assert.equal(browser.status, 1, browser.stderr);
	assert.ok(browser.report);
	assert.equal(browser.report.lane, "browser");
	assert.equal(browser.report.ok, false);
	assert.match(
		browser.report.errors.join("\n"),
		/manifest lists no test modules/,
	);

	const electron = runCli(fixture, [
		"--lane",
		"electron",
		"--out",
		fixture.vsDir,
		"--json",
		fixture.reportPath,
		"--variant",
		"Full",
	]);

	assert.equal(electron.status, 3, electron.stderr);
	assert.ok(electron.report);
	assert.equal(electron.report.lane, "electron");
	assert.equal(electron.report.ok, false);
	assert.match(electron.report.errors.join("\n"), /not wired/);
});
