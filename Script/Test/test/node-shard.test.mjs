/**
 * # Script/Test/test/node-shard.test.mjs: bounded shard fan-out, report merge
 * and the Node-lane applicability overlay integration.
 */

import assert from "node:assert/strict";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { test } from "node:test";

import { resolveNodeRuntime, runNodeLane } from "../lib/node-lane.mjs";
import { mergeShardReports, REPORT_SCHEMA } from "../lib/report.mjs";
import { makeFixture, REPO_ROOT, runCLI, SOURCES } from "./helpers/fixture.mjs";

/**
 * @param {string} moduleID
 * @param {Record<string, unknown>} [extra]
 */
function mod(moduleID, extra = {}) {
	return { module: moduleID, layer: "common", kind: "test", ...extra };
}

test("mergeShardReports: de-duplicates carried modules, recomputes totals and sums applicability", () => {
	const hostEntry = {
		failed: 0,
		failures: [],
		kind: "test",
		layer: "common",
		module: "vs/host/inapplicable.test",
		passed: 0,
		pending: 0,
		reason: 'layer "browser" is browser-only',
		state: "not_applicable",
	};
	const shard0 = {
		applicability: {
			digest: "abc",
			matched: 1,
			profile: "land",
			schema: "land.test.applicability.v1",
		},
		errors: [],
		modules: [
			{
				failed: 0,
				failures: [],
				module: "vs/a.test",
				notApplicableTests: 1,
				passed: 2,
				pending: 0,
				state: "passed",
			},
			{ ...hostEntry },
		],
		schema: REPORT_SCHEMA,
		selection: { grep: null, modules: null },
		warnings: ["shared warning"],
	};
	const shard1 = {
		applicability: {
			digest: "abc",
			matched: 2,
			profile: "land",
			schema: "land.test.applicability.v1",
		},
		errors: ["shard error"],
		modules: [
			{
				failed: 1,
				failures: [{ message: "boom", title: "fails", type: "test" }],
				module: "vs/b.test",
				passed: 1,
				pending: 0,
				state: "failed",
			},
			{ ...hostEntry },
		],
		schema: REPORT_SCHEMA,
		selection: { grep: null, modules: null },
		warnings: ["shared warning", "second warning"],
	};

	const merged = mergeShardReports([shard0, shard1]);

	assert.deepEqual(
		merged.modules.map((module) => module.module),
		["vs/a.test", "vs/host/inapplicable.test", "vs/b.test"],
	);
	assert.equal(merged.totals.modules, 3);
	assert.equal(merged.totals.passed, 3);
	assert.equal(merged.totals.failed, 1);
	assert.equal(merged.totals.passedModules, 1);
	assert.equal(merged.totals.failedModules, 1);
	assert.equal(merged.totals.notApplicable, 1);
	assert.equal(merged.totals.notApplicableTests, 1);
	assert.equal(merged.ok, false);
	assert.deepEqual(merged.errors, ["shard error"]);
	assert.deepEqual(merged.warnings, ["shared warning", "second warning"]);
	assert.deepEqual(merged.applicability, {
		digest: "abc",
		matched: 3,
		profile: "land",
		schema: "land.test.applicability.v1",
	});
	assert.deepEqual(merged.shards, { count: 2, index: null });
	assert.throws(() => mergeShardReports([]), /non-empty report array/);
});

test("node lane --jobs 2: bounded shards merge into one canonical manifest-ordered report", (t) => {
	const fixture = makeFixture({
		files: {
			"vs/base/test/common/a.test": SOURCES.pass,
			"vs/base/test/common/b.test": SOURCES.pass,
			"vs/base/test/common/c.test": SOURCES.pass,
			"vs/base/test/common/d.test": SOURCES.pass,
		},
		modules: [
			mod("vs/base/test/common/a.test"),
			mod("vs/base/test/common/b.test"),
			mod("vs/base/test/common/c.test"),
			mod("vs/base/test/common/d.test"),
		],
	});
	t.after(() => fixture.cleanup());

	const result = runCLI(fixture, [
		"--lane",
		"node",
		"--out",
		fixture.vsDir,
		"--json",
		fixture.reportPath,
		"--reporter",
		"none",
		"--jobs",
		"2",
	]);

	assert.equal(result.status, 0, result.stderr);
	assert.ok(result.report, result.stderr);
	assert.equal(result.report.ok, true);
	assert.equal(result.report.totals.modules, 4);
	assert.equal(result.report.totals.passed, 8);
	assert.equal(result.report.totals.failed, 0);
	assert.equal(result.report.totals.passedModules, 4);
	assert.deepEqual(
		result.report.modules.map((module) => module.module),
		[
			"vs/base/test/common/a.test",
			"vs/base/test/common/b.test",
			"vs/base/test/common/c.test",
			"vs/base/test/common/d.test",
		],
	);
	assert.ok(
		result.report.modules.every((module) => module.state === "passed"),
		JSON.stringify(result.report.modules),
	);
	assert.deepEqual(result.report.shards, { count: 2, index: null });
	assert.equal(
		result.report.errors.length,
		0,
		JSON.stringify(result.report.errors),
	);
	assert.deepEqual(result.report.warnings, []);
	// The report records the runtime that actually executed the workers.
	const runtime = resolveNodeRuntime(REPO_ROOT);
	assert.equal(result.report.nodeRuntime.source, runtime.source);
});

test("node lane --jobs 2: a failure in one shard fails the merged report with exact totals", (t) => {
	const fixture = makeFixture({
		files: {
			"vs/base/test/common/a.test": SOURCES.pass,
			"vs/base/test/common/b.test": SOURCES.fail,
			"vs/base/test/common/c.test": SOURCES.pass,
			"vs/base/test/common/d.test": SOURCES.pass,
		},
		modules: [
			mod("vs/base/test/common/a.test"),
			mod("vs/base/test/common/b.test"),
			mod("vs/base/test/common/c.test"),
			mod("vs/base/test/common/d.test"),
		],
	});
	t.after(() => fixture.cleanup());

	const result = runCLI(fixture, [
		"--lane",
		"node",
		"--out",
		fixture.vsDir,
		"--json",
		fixture.reportPath,
		"--reporter",
		"none",
		"--jobs",
		"2",
	]);

	assert.equal(result.status, 1, result.stderr);
	assert.ok(result.report, result.stderr);
	assert.equal(result.report.ok, false);
	assert.equal(result.report.totals.modules, 4);
	assert.equal(result.report.totals.passed, 7);
	assert.equal(result.report.totals.failed, 1);
	assert.equal(result.report.totals.failedModules, 1);
	assert.equal(result.report.totals.passedModules, 3);
	const failed = result.report.modules.find(
		(module) => module.module === "vs/base/test/common/b.test",
	);
	assert.equal(failed.state, "failed");
	assert.equal(failed.failed, 1);
	assert.equal(failed.failures[0].title, "fail suite fails as expected");
});

test("node lane --jobs 4: host-inapplicable entries carried by every shard collapse to one, empty shards are harmless", (t) => {
	const fixture = makeFixture({
		files: {
			"vs/base/test/common/a.test": SOURCES.pass,
			"vs/base/test/common/b.test": SOURCES.pass,
		},
		modules: [
			mod("vs/base/test/common/a.test"),
			{
				kind: "test",
				layer: "browser",
				module: "vs/base/test/browser/dom.test",
			},
			mod("vs/base/test/common/b.test"),
		],
	});
	t.after(() => fixture.cleanup());

	const result = runCLI(fixture, [
		"--lane",
		"node",
		"--out",
		fixture.vsDir,
		"--json",
		fixture.reportPath,
		"--reporter",
		"none",
		"--jobs",
		"4",
	]);

	assert.equal(result.status, 0, result.stderr);
	assert.ok(result.report, result.stderr);
	assert.equal(result.report.ok, true);
	assert.equal(result.report.totals.modules, 3);
	assert.equal(result.report.totals.notApplicable, 1);
	assert.equal(result.report.totals.passed, 4);
	assert.equal(result.report.totals.passedModules, 2);
	assert.deepEqual(result.report.shards, { count: 4, index: null });
	assert.deepEqual(
		result.report.modules.map((module) => module.module),
		[
			"vs/base/test/common/a.test",
			"vs/base/test/browser/dom.test",
			"vs/base/test/common/b.test",
		],
	);
	const host = result.report.modules[1];
	assert.equal(host.state, "not_applicable");
	assert.match(host.reason, /browser/);
	assert.deepEqual(host.failures, []);
	assert.deepEqual(result.report.errors, []);
});

test("node lane --shard 1/2: runs only its deterministic runnable slice and records the assignment", (t) => {
	const fixture = makeFixture({
		files: {
			"vs/base/test/common/a.test": SOURCES.pass,
			"vs/base/test/common/b.test": SOURCES.pass,
			"vs/base/test/common/c.test": SOURCES.pass,
			"vs/base/test/common/d.test": SOURCES.pass,
		},
		modules: [
			mod("vs/base/test/common/a.test"),
			mod("vs/base/test/common/b.test"),
			mod("vs/base/test/common/c.test"),
			mod("vs/base/test/common/d.test"),
		],
	});
	t.after(() => fixture.cleanup());

	const result = runCLI(fixture, [
		"--lane",
		"node",
		"--out",
		fixture.vsDir,
		"--json",
		fixture.reportPath,
		"--reporter",
		"none",
		"--shard",
		"1/2",
	]);

	assert.equal(result.status, 0, result.stderr);
	assert.ok(result.report, result.stderr);
	assert.equal(result.report.ok, true);
	assert.deepEqual(result.report.shards, { count: 2, index: 1 });
	assert.deepEqual(
		result.report.modules.map((module) => module.module),
		["vs/base/test/common/b.test", "vs/base/test/common/d.test"],
	);
	assert.equal(result.report.totals.modules, 2);
	assert.equal(result.report.totals.passed, 4);
	assert.deepEqual(result.report.errors, []);
});

test("node lane rejects out-of-range --jobs/--shard values as usage errors", (t) => {
	const fixture = makeFixture({ modules: [] });
	t.after(() => fixture.cleanup());

	for (const extra of [
		["--jobs", "0"],
		["--jobs", "33"],
		["--jobs", "two"],
		["--shard", "2/2"],
		["--shard", "x"],
		["--jobs", "2", "--shard", "0/2"],
	]) {
		const result = runCLI(fixture, [
			"--lane",
			"node",
			"--out",
			fixture.vsDir,
			"--json",
			fixture.reportPath,
			...extra,
		]);

		assert.equal(result.status, 2, `${extra.join(" ")}: ${result.stderr}`);
		assert.match(result.stderr, /--jobs|--shard/);
	}
});

/**
 * @param {string} title
 * @param {string} body
 */
function moduleSource(title, body) {
	return `import assert from "node:assert/strict";

suite("applicability fixture", () => {
	test("passes stays", () => {
		assert.ok(true);
	});

	test(${JSON.stringify(title)}, () => {
		${body}
	});
});
`;
}

test("node lane: applicability overlay classifies declared failures, preserves passes, and records provenance", async (t) => {
	const fixture = makeFixture({
		files: {
			"vs/base/test/common/mixed.test": moduleSource(
				"fails as expected",
				'assert.equal(1, 2, "declared intentional difference");',
			),
		},
		modules: [mod("vs/base/test/common/mixed.test")],
	});
	const profileRoot = fs.mkdtempSync(
		path.join(os.tmpdir(), "land-test-profile-"),
	);
	t.after(() => {
		fixture.cleanup();
		fs.rmSync(profileRoot, { force: true, recursive: true });
	});
	const profilePath = path.join(profileRoot, "profile.json");
	fs.writeFileSync(
		profilePath,
		JSON.stringify({
			profile: "shard-test",
			rules: [
				{
					class: "intentional-variant",
					evidence: "test-only evidence",
					id: "declared-fixture-difference",
					module: "vs/base/test/common/mixed.test",
					reason: "test-only: declared fixture difference",
					titles: ["applicability fixture fails as expected"],
				},
			],
			schema: "land.test.applicability.v1",
		}),
		"utf8",
	);

	const result = await runNodeLane({
		applicabilityProfilePath: profilePath,
		cwd: process.cwd(),
		grep: null,
		includeTests: false,
		modules: [],
		out: fixture.vsDir,
		repoRoot: REPO_ROOT,
		reporter: "none",
		timeout: 5000,
		variant: null,
	});

	assert.equal(
		result.exitCode,
		0,
		JSON.stringify({
			errors: result.report.errors,
			warnings: result.report.warnings,
		}),
	);
	assert.equal(result.report.ok, true);
	assert.deepEqual(result.report.errors, []);
	assert.deepEqual(result.report.warnings, []);
	assert.equal(result.report.totals.passed, 1);
	assert.equal(result.report.totals.failed, 0);
	assert.equal(result.report.totals.failedModules, 0);
	assert.equal(result.report.totals.passedModules, 1);
	assert.equal(result.report.totals.notApplicableTests, 1);
	const module = result.report.modules[0];
	assert.equal(module.state, "passed");
	assert.equal(module.passed, 1);
	assert.equal(module.failed, 0);
	assert.deepEqual(module.failures, []);
	assert.equal(module.notApplicableTests, 1);
	assert.equal(module.notApplicableFailures.length, 1);
	assert.equal(
		module.notApplicableFailures[0].title,
		"applicability fixture fails as expected",
	);
	assert.equal(
		module.notApplicableFailures[0].ruleID,
		"declared-fixture-difference",
	);
	assert.equal(
		module.notApplicableFailures[0].applicability,
		"not_applicable",
	);
	assert.match(result.report.applicability.digest, /^[0-9a-f]{64}$/);
	assert.equal(result.report.applicability.matched, 1);
	assert.equal(result.report.applicability.profile, "shard-test");
	assert.equal(
		result.report.applicability.schema,
		"land.test.applicability.v1",
	);
});

test("node lane: an unknown failure beside a declared one still fails the module", async (t) => {
	const fixture = makeFixture({
		files: {
			"vs/base/test/common/mixed.test": `import assert from "node:assert/strict";

suite("applicability fixture", () => {
	test("passes stays", () => {
		assert.ok(true);
	});

	test("fails as expected", () => {
		assert.equal(1, 2, "declared intentional difference");
	});

	test("unknown real failure", () => {
		assert.equal(3, 4, "must not be masked");
	});
});
`,
		},
		modules: [mod("vs/base/test/common/mixed.test")],
	});
	const profileRoot = fs.mkdtempSync(
		path.join(os.tmpdir(), "land-test-profile-"),
	);
	t.after(() => {
		fixture.cleanup();
		fs.rmSync(profileRoot, { force: true, recursive: true });
	});
	const profilePath = path.join(profileRoot, "profile.json");
	fs.writeFileSync(
		profilePath,
		JSON.stringify({
			profile: "shard-test",
			rules: [
				{
					class: "intentional-variant",
					evidence: "test-only evidence",
					id: "declared-fixture-difference",
					module: "vs/base/test/common/mixed.test",
					reason: "test-only: declared fixture difference",
					titles: ["applicability fixture fails as expected"],
				},
			],
			schema: "land.test.applicability.v1",
		}),
		"utf8",
	);

	const result = await runNodeLane({
		applicabilityProfilePath: profilePath,
		cwd: process.cwd(),
		grep: null,
		includeTests: false,
		modules: [],
		out: fixture.vsDir,
		repoRoot: REPO_ROOT,
		reporter: "none",
		timeout: 5000,
		variant: null,
	});

	assert.equal(result.exitCode, 1);
	assert.equal(result.report.ok, false);
	assert.equal(result.report.totals.passed, 1);
	assert.equal(result.report.totals.failed, 1);
	assert.equal(result.report.totals.failedModules, 1);
	assert.equal(result.report.totals.notApplicableTests, 1);
	const module = result.report.modules[0];
	assert.equal(module.state, "failed");
	assert.equal(module.failed, 1);
	assert.equal(module.passed, 1);
	assert.equal(module.notApplicableTests, 1);
	assert.deepEqual(
		module.failures.map((failure) => failure.title),
		["applicability fixture unknown real failure"],
	);
});

test("node lane: a malformed applicability profile warns and masks nothing", async (t) => {
	const fixture = makeFixture({
		files: {
			"vs/base/test/common/mixed.test": moduleSource(
				"fails as expected",
				'assert.equal(1, 2, "must stay a failure");',
			),
		},
		modules: [mod("vs/base/test/common/mixed.test")],
	});
	const profileRoot = fs.mkdtempSync(
		path.join(os.tmpdir(), "land-test-profile-"),
	);
	t.after(() => {
		fixture.cleanup();
		fs.rmSync(profileRoot, { force: true, recursive: true });
	});
	const profilePath = path.join(profileRoot, "profile.json");
	fs.writeFileSync(
		profilePath,
		JSON.stringify({
			rules: [{ id: "bad" }],
			schema: "land.test.applicability.v1",
		}),
		"utf8",
	);

	const result = await runNodeLane({
		applicabilityProfilePath: profilePath,
		cwd: process.cwd(),
		grep: null,
		includeTests: false,
		modules: [],
		out: fixture.vsDir,
		repoRoot: REPO_ROOT,
		reporter: "none",
		timeout: 5000,
		variant: null,
	});

	assert.equal(result.exitCode, 1);
	assert.equal(result.report.ok, false);
	assert.equal(result.report.totals.failed, 1);
	assert.equal(result.report.totals.failedModules, 1);
	assert.equal(result.report.modules[0].state, "failed");
	assert.equal(result.report.applicability, undefined);
	assert.ok(
		result.report.warnings.some((warning) =>
			warning.startsWith("applicability overlay skipped:"),
		),
		JSON.stringify(result.report.warnings),
	);
});
