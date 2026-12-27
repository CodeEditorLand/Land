import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import { test } from "node:test";
import { makeFixture, runCli } from "./helpers/fixture.mjs";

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
 * @param {string} moduleId
 * @param {Record<string, unknown>} [extra]
 */
function mod(moduleId, extra = {}) {
	return { module: moduleId, layer: "common", kind: "test", ...extra };
}

test("node lane: a module throwing during suite registration cannot poison or absorb later modules", (t) => {
	const fixture = makeFixture({
		files: {
			"vs/base/test/common/leak.test": `suite("leaking suite", () => {
	teardown(function () {
		if (this.currentTest && this.currentTest.title === "later module test") {
			throw new Error("inherited teardown must not run for another module");
		}
	});
	test("partial test registered before the throw", () => {});
	test("another partial test", () => {});
	throw new Error("registration boom");
});
`,
			"vs/base/test/common/after.test": `suite("later suite", () => {
	setup(() => {});
	teardown(() => {});
	test("later module test", () => {});
	suite("nested", () => {
		test("nested test", () => {});
	});
});
`,
			"vs/base/test/common/rootLater.test": `test("root-level later test", () => {});
`,
			"vs/base/test/common/sameTitleA.test": `suite("shared title", () => {
	test("same test name", () => {});
});
`,
			"vs/base/test/common/sameTitleB.test": `suite("shared title", () => {
	test("same test name", () => {});
});
`,
		},
		modules: [
			mod("vs/base/test/common/leak.test"),
			mod("vs/base/test/common/after.test"),
			mod("vs/base/test/common/rootLater.test"),
			mod("vs/base/test/common/sameTitleA.test"),
			mod("vs/base/test/common/sameTitleB.test"),
		],
	});
	t.after(() => fixture.cleanup());

	const result = runNode(fixture);

	assert.equal(result.status, 1, result.stderr);
	assert.ok(result.report, result.stderr);
	assert.equal(result.report.ok, false);
	assert.deepEqual(result.report.errors, []);
	assert.equal(result.report.totals.modules, 5);
	assert.equal(result.report.totals.errorModules, 1);
	assert.equal(result.report.totals.emptyModules, 0);
	assert.equal(result.report.totals.passed, 5);
	assert.equal(result.report.totals.failed, 0);
	assert.equal(result.report.totals.passedModules, 4);

	const byModule = Object.fromEntries(
		result.report.modules.map((module) => [module.module, module]),
	);

	const leak = byModule["vs/base/test/common/leak.test"];

	assert.equal(leak.state, "error");
	assert.equal(leak.passed, 0);
	assert.equal(leak.failed, 0);
	assert.equal(leak.pending, 0);
	assert.equal(leak.failures[0].type, "load");
	assert.match(leak.failures[0].message, /registration boom/);

	for (const [moduleId, passed] of [
		["vs/base/test/common/after.test", 2],
		["vs/base/test/common/rootLater.test", 1],
		["vs/base/test/common/sameTitleA.test", 1],
		["vs/base/test/common/sameTitleB.test", 1],
	]) {
		const entry = byModule[moduleId];

		assert.equal(entry.state, "passed", moduleId);
		assert.equal(entry.passed, passed, moduleId);
		assert.equal(entry.failed, 0, moduleId);
		assert.deepEqual(entry.failures, [], moduleId);
	}
});

test("node lane: module stats count only tests registered by that module, including include-tests entries", (t) => {
	const fixture = makeFixture({
		files: {
			"vs/base/test/common/first.test": `suite("shared suite title", () => {
	test("first one", () => {});
	test("first two", () => {});
});
`,
			"vs/base/test/common/second.test": `suite("shared suite title", () => {
	test("second only", () => {});
});
`,
		},
		modules: [
			mod("vs/base/test/common/first.test"),
			mod("vs/base/test/common/second.test"),
		],
	});
	t.after(() => fixture.cleanup());

	const result = runNode(fixture, ["--include-tests"]);

	assert.equal(result.status, 0, result.stderr);
	assert.ok(result.report, result.stderr);
	assert.equal(result.report.totals.passed, 3);
	assert.equal(result.report.totals.passedModules, 2);
	assert.equal(result.report.totals.modules, 2);

	const [first, second] = result.report.modules;

	assert.equal(first.module, "vs/base/test/common/first.test");
	assert.equal(first.passed, 2);
	assert.deepEqual(
		first.tests.map((entry) => entry.title),
		["shared suite title first one", "shared suite title first two"],
	);
	assert.equal(second.module, "vs/base/test/common/second.test");
	assert.equal(second.passed, 1);
	assert.deepEqual(
		second.tests.map((entry) => entry.title),
		["shared suite title second only"],
	);
});

test("node lane: test.file is the upstream module-relative id and snapshot fixture paths use a scratch src tree", (t) => {
	const fixture = makeFixture({
		files: {
			"vs/base/test/common/relative.test": `import assert from "node:assert/strict";
import fs from "node:fs";
import { fileURLToPath } from "node:url";

const originalSnapshot = __ORIGINAL_SNAPSHOT__;
const originalActual = originalSnapshot + ".actual";

suite("relative file id and fixture root", () => {
	test("test.file is the module-relative id", function () {
		assert.equal(this.test.file, "vs/base/test/common/relative.test");
	});

	test("snapshot paths resolve under the fixture root src tree", async function () {
		const root = new URL(globalThis._VSCODE_FILE_ROOT);

		assert.ok(globalThis._VSCODE_FILE_ROOT.endsWith("/out/"), globalThis._VSCODE_FILE_ROOT);
		assert.ok(fs.existsSync(fileURLToPath(new URL("vs/base/test/common/relative.test.js", root))));

		const src = new URL("../src/", root);
		const parts = this.test.file.split(/[/\\\\]/g);
		const snapshotsDir = new URL([...parts.slice(0, -1), "__snapshots__", ""].join("/"), src);
		const expected = fileURLToPath(new URL("relative.test.0.snap", snapshotsDir));
		const actual = fileURLToPath(new URL("relative.test.0.snap.actual", snapshotsDir));

		assert.equal(await globalThis.__readFileInTests(expected), "hello snapshot\\n");

		await globalThis.__mkdirPInTests(fileURLToPath(snapshotsDir));
		await globalThis.__writeFileInTests(actual, "overlay only");

		assert.equal(await globalThis.__readFileInTests(actual), "overlay only");
		assert.equal(fs.existsSync(actual), false, "overlay writes must not appear in the linked src tree");
		assert.equal(fs.existsSync(originalActual), false, "overlay writes must not touch the fixture source tree");
		assert.equal(fs.readFileSync(originalSnapshot, "utf8"), "hello snapshot\\n");
	});

	test("unlinking a shared snapshot hides it for this run only", async function () {
		const src = new URL("../src/", new URL(globalThis._VSCODE_FILE_ROOT));
		const snapshotsDir = new URL("vs/base/test/common/__snapshots__/", src);
		const expected = fileURLToPath(new URL("relative.test.0.snap", snapshotsDir));

		await globalThis.__unlinkInTests(expected);
		await assert.rejects(
			globalThis.__readFileInTests(expected),
			(error) => error.code === "ENOENT"
		);

		const entries = await globalThis.__readDirInTests(fileURLToPath(snapshotsDir));

		assert.equal(entries.includes("relative.test.0.snap"), false);
		assert.equal(fs.existsSync(expected), true, "the shared snapshot stays on disk");
		assert.equal(fs.readFileSync(originalSnapshot, "utf8"), "hello snapshot\\n");
	});
});
`,
		},
		sourceAssets: {
			"vs/base/test/common/__snapshots__/relative.test.0.snap":
				"hello snapshot\n",
		},
		modules: [mod("vs/base/test/common/relative.test")],
	});
	t.after(() => fixture.cleanup());

	const moduleFile = path.join(
		fixture.vsDir,
		"base",
		"test",
		"common",
		"relative.test.js",
	);
	const originalSnapshot = path.join(
		fixture.root,
		"src",
		"vs",
		"base",
		"test",
		"common",
		"__snapshots__",
		"relative.test.0.snap",
	);
	const source = fs
		.readFileSync(moduleFile, "utf8")
		.replace("__ORIGINAL_SNAPSHOT__", JSON.stringify(originalSnapshot));

	fs.writeFileSync(moduleFile, source, "utf8");

	const result = runNode(fixture);

	assert.equal(result.status, 0, result.stderr);
	assert.ok(result.report, result.stderr);
	assert.equal(result.report.ok, true);
	assert.equal(result.report.totals.passed, 3);
	assert.equal(result.report.totals.failed, 0);

	const entry = result.report.modules[0];

	assert.equal(entry.module, "vs/base/test/common/relative.test");
	assert.equal(entry.state, "passed");
	assert.equal(entry.passed, 3);
	assert.equal(
		fs.readFileSync(originalSnapshot, "utf8"),
		"hello snapshot\n",
	);
	assert.equal(fs.existsSync(originalSnapshot + ".actual"), false);
	assert.equal(
		fs.existsSync(
			path.join(fixture.vsDir, "base", "test", "common", "__snapshots__"),
		),
		false,
		"the staged fixture tree must not receive snapshot writes",
	);
});

test("node lane: root hooks registered by a cached helper module apply to every module once, like upstream's single Mocha", (t) => {
	const fixture = makeFixture({
		files: {
			"vs/base/test/common/sharedHooks.js": `globalThis.__landRootHookRuns = 0;

setup(() => {
	globalThis.__landRootHookRuns++;
});
`,
			// Loaded before the helper is imported: upstream runs all loaded
			// suites under the helper's root hooks too.
			"vs/base/test/common/loadedFirst.test": `import assert from "node:assert/strict";

	suite("loaded first", () => {
		test("sees the helper root hooks registered later", () => {
		assert.equal(globalThis.__landRootHookRuns, 1);
	});
});
`,
			"vs/base/test/common/importsHelper.test": `import assert from "node:assert/strict";
import "./sharedHooks.js";

	suite("imports helper", () => {
		test("runs the helper setup hook once", () => {
		assert.equal(globalThis.__landRootHookRuns, 2);
	});
});
`,
		},
		modules: [
			mod("vs/base/test/common/loadedFirst.test"),
			mod("vs/base/test/common/importsHelper.test"),
		],
	});
	t.after(() => fixture.cleanup());

	const result = runNode(fixture);

	assert.equal(result.status, 0, result.stderr);
	assert.ok(result.report, result.stderr);
	assert.equal(result.report.ok, true);
	assert.equal(result.report.totals.passed, 2);
	assert.equal(result.report.totals.failed, 0);
	assert.deepEqual(
		result.report.modules.map((module) => [module.module, module.passed]),
		[
			["vs/base/test/common/loadedFirst.test", 1],
			["vs/base/test/common/importsHelper.test", 1],
		],
	);
});

test("node lane: a module that disables the Mocha timeout and never settles is bounded by the watchdog", (t) => {
	const fixture = makeFixture({
		files: {
			"vs/base/test/common/hang.test": `suite("hanging suite", () => {
	test("never settles and disables the timeout", function () {
		this.timeout(0);
		return new Promise(() => {});
	});
});
`,
			"vs/base/test/common/afterHang.test": `suite("after hang", () => {
	test("still runs after a stuck module", () => {});
});
`,
		},
		modules: [
			mod("vs/base/test/common/hang.test"),
			mod("vs/base/test/common/afterHang.test"),
		],
	});
	t.after(() => fixture.cleanup());

	const result = runCli(
		fixture,
		[
			"--lane",
			"node",
			"--out",
			fixture.vsDir,
			"--json",
			fixture.reportPath,
			"--reporter",
			"none",
		],
		{ env: { LAND_TEST_WATCHDOG_MS: "1500" } },
	);

	assert.equal(result.status, 1, result.stderr);
	assert.ok(result.report, result.stderr);
	assert.equal(result.report.ok, false);
	assert.equal(result.report.totals.modules, 2);
	assert.equal(result.report.totals.failedModules, 1);
	assert.equal(result.report.totals.passedModules, 1);
	assert.equal(result.report.totals.passed, 1);

	const [hang, afterHang] = result.report.modules;

	assert.equal(hang.module, "vs/base/test/common/hang.test");
	assert.equal(hang.state, "failed");
	assert.equal(hang.failures.at(-1).type, "timeout");
	assert.match(hang.failures.at(-1).message, /watchdog window/);
	assert.equal(afterHang.module, "vs/base/test/common/afterHang.test");
	assert.equal(afterHang.state, "passed");
	assert.equal(afterHang.passed, 1);
});

test("node lane: a test module imported by another test module for helpers keeps its own stats", (t) => {
	const fixture = makeFixture({
		files: {
			"vs/base/test/common/helperWithTests.test": `export class Helper {
	value() {
		return 42;
	}
}

suite("helper module tests", () => {
	test("helper test runs once", () => {});
});
`,
			"vs/base/test/common/importer.test": `import assert from "node:assert/strict";
import { Helper } from "./helperWithTests.test.js";

suite("importer tests", () => {
	test("uses the helper export without absorbing its tests", () => {
		assert.equal(new Helper().value(), 42);
	});
});
`,
		},
		modules: [
			mod("vs/base/test/common/importer.test"),
			mod("vs/base/test/common/helperWithTests.test"),
		],
	});
	t.after(() => fixture.cleanup());

	const result = runNode(fixture);

	assert.equal(result.status, 0, result.stderr);
	assert.ok(result.report, result.stderr);
	assert.equal(result.report.ok, true);
	assert.equal(result.report.totals.passed, 2);
	assert.equal(result.report.totals.passedModules, 2);
	assert.deepEqual(
		result.report.modules.map((module) => [module.module, module.passed]),
		[
			["vs/base/test/common/importer.test", 1],
			["vs/base/test/common/helperWithTests.test", 1],
		],
	);
});
