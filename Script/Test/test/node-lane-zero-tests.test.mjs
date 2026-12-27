import assert from "node:assert/strict";
import { test } from "node:test";
import { makeFixture, runCli, SOURCES } from "./helpers/fixture.mjs";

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

const BENIGN_EMPTIES = [
	[
		"vs/base/test/common/filters.perf.test",
		/_enablePerf = false/,
	],
	["vs/base/test/node/uri.perf.test", /unconditional early return/],
	[
		"vs/platform/agentHost/test/node/mapSessionEvents.perf.test",
		/VSCODE_AGENT_HOST_EVENTS_JSONL/,
	],
	[
		"vs/workbench/contrib/themes/test/node/colorRegistryExport.test",
		/VSCODE_COLOR_REGISTRY_EXPORT/,
	],
	[
		"vs/platform/agentHost/test/node/pluginStorage.test",
		/folded into AgentPluginManager/,
	],
	[
		"vs/workbench/services/textfile/test/common/textFileService.io.test",
		/exporting createSuite/,
	],
];

test("node lane: documented benign zero-test modules are non-failing not_applicable with reasons", (t) => {
	/** @type {Record<string, string>} */
	const files = {
		"vs/base/test/common/pass.test": SOURCES.pass,
	};
	/** @type {Array<Record<string, unknown>>} */
	const modules = [mod("vs/base/test/common/pass.test")];

	for (const [moduleId] of BENIGN_EMPTIES) {
		files[moduleId] = "// registers no tests by design\nexport {};\n";
		modules.push(mod(moduleId));
	}

	const fixture = makeFixture({ files, modules });
	t.after(() => fixture.cleanup());

	const result = runNode(fixture);

	assert.equal(result.status, 0, result.stderr);
	assert.ok(result.report, result.stderr);
	assert.equal(result.report.ok, true);
	assert.deepEqual(result.report.errors, []);
	assert.equal(result.report.totals.passed, 2);
	assert.equal(result.report.totals.emptyModules, 0);
	assert.equal(result.report.totals.failedModules, 0);
	assert.equal(result.report.totals.notApplicable, BENIGN_EMPTIES.length);
	assert.equal(result.report.totals.passedModules, 1);

	const byModule = Object.fromEntries(
		result.report.modules.map((module) => [module.module, module]),
	);

	for (const [moduleId, pattern] of BENIGN_EMPTIES) {
		const entry = byModule[moduleId];

		assert.equal(entry.state, "not_applicable", moduleId);
		assert.match(entry.reason, /benign zero-test module/, moduleId);
		assert.match(entry.reason, pattern, moduleId);
		assert.deepEqual(entry.failures, [], moduleId);
		assert.equal(entry.passed, 0, moduleId);
		assert.equal(entry.failed, 0, moduleId);
	}
});

test("node lane: a run of only benign zero-test modules is an expected non-failing empty run", (t) => {
	const moduleId = "vs/base/test/common/filters.perf.test";
	const fixture = makeFixture({
		files: { [moduleId]: "// perf gate is off\nexport {};\n" },
		modules: [mod(moduleId)],
	});
	t.after(() => fixture.cleanup());

	const result = runNode(fixture);

	assert.equal(result.status, 0, result.stderr);
	assert.ok(result.report, result.stderr);
	assert.equal(result.report.ok, true);
	assert.deepEqual(result.report.errors, []);
	assert.equal(result.report.modules[0].state, "not_applicable");
	assert.equal(result.report.totals.emptyModules, 0);
	assert.equal(result.report.totals.notApplicable, 1);
});

test("node lane: an unlisted zero-test module still fails as empty", (t) => {
	const fixture = makeFixture({
		files: { "vs/base/test/common/mystery.test": "// registers no tests\n" },
		modules: [mod("vs/base/test/common/mystery.test")],
	});
	t.after(() => fixture.cleanup());

	const result = runNode(fixture);

	assert.equal(result.status, 1, result.stderr);
	assert.ok(result.report, result.stderr);
	assert.equal(result.report.ok, false);
	assert.equal(result.report.modules[0].state, "empty");
	assert.equal(result.report.modules[0].failures[0].type, "empty");
	assert.match(
		result.report.modules[0].failures[0].message,
		/registered no tests/,
	);
	assert.equal(result.report.totals.emptyModules, 1);
});

test("node lane: benign Canceled unhandled rejections are suppressed into one non-failing warning", (t) => {
	const fixture = makeFixture({
		files: {
			"vs/base/test/common/canceledNoise.test": `const delay = (ms) => new Promise((resolve) => setTimeout(resolve, ms));

suite("canceled noise", () => {
	test("cancelled async work leaves unhandled Canceled rejections", async () => {
		const cancellation = new Error("Canceled");
		cancellation.name = "Canceled";

		Promise.reject(cancellation);
		Promise.reject("Canceled");
		Promise.reject(Object.assign(new Error("Canceled"), { name: "CancellationError" }));
		await delay(50);
	});
});
`,
		},
		modules: [mod("vs/base/test/common/canceledNoise.test")],
	});
	t.after(() => fixture.cleanup());

	const result = runNode(fixture);

	assert.equal(result.status, 0, result.stderr);
	assert.ok(result.report, result.stderr);
	assert.equal(result.report.ok, true);
	assert.deepEqual(result.report.errors, []);
	assert.equal(result.report.totals.passed, 1);
	assert.match(
		result.report.warnings.join("\n"),
		/suppressed 3 benign unhandledRejection\(s\) with message "Canceled"/,
	);
});

test("node lane: real unhandled rejections still fail and are deduplicated to one error", (t) => {
	const fixture = makeFixture({
		files: {
			"vs/base/test/common/realRejection.test": `const delay = (ms) => new Promise((resolve) => setTimeout(resolve, ms));

suite("real rejection", () => {
	test("leaves an unhandled real failure", async () => {
		Promise.reject(new Error("real boom"));
		Promise.reject(new Error("real boom"));
		Promise.reject(new TypeError("real type boom"));
		await delay(50);
	});
});
`,
		},
		modules: [mod("vs/base/test/common/realRejection.test")],
	});
	t.after(() => fixture.cleanup());

	const result = runNode(fixture);

	assert.equal(result.status, 1, result.stderr);
	assert.ok(result.report, result.stderr);
	assert.equal(result.report.ok, false);
	assert.equal(result.report.totals.passed, 1);
	assert.deepEqual(result.report.errors, [
		"unhandledRejection: real boom",
		"unhandledRejection: real type boom",
	]);
});

test("node lane: a mix of Canceled noise and a real unhandled rejection keeps only the real failure", (t) => {
	const fixture = makeFixture({
		files: {
			"vs/base/test/common/mixedRejection.test": `const delay = (ms) => new Promise((resolve) => setTimeout(resolve, ms));

suite("mixed rejection", () => {
	test("leaves one benign and one real rejection", async () => {
		const cancellation = new Error("Canceled");
		cancellation.name = "Canceled";

		Promise.reject(cancellation);
		Promise.reject(new Error("actual bug"));
		await delay(50);
	});
});
`,
		},
		modules: [mod("vs/base/test/common/mixedRejection.test")],
	});
	t.after(() => fixture.cleanup());

	const result = runNode(fixture);

	assert.equal(result.status, 1, result.stderr);
	assert.ok(result.report, result.stderr);
	assert.equal(result.report.ok, false);
	assert.deepEqual(result.report.errors, ["unhandledRejection: actual bug"]);
	assert.match(
		result.report.warnings.join("\n"),
		/suppressed 1 benign unhandledRejection\(s\)/,
	);
});
