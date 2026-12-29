import assert from "node:assert/strict";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { test } from "node:test";

import {
	matchesGlob,
	NODE_EXCLUDE_GLOBS,
	nodeEligibility,
} from "../lib/eligibility.mjs";
import {
	deriveLayer,
	ManifestError,
	moduleFilePath,
	normalizeModuleID,
	packageIdentityFor,
	parseManifest,
	resolveOut,
	toUpstreamTestPath,
} from "../lib/manifest.mjs";

test("parses the current Rest schema-1 manifest exactly", () => {
	const manifest = parseManifest(
		JSON.stringify({
			generator: "Rest Test::Stage",
			harness: ["harness.html", "runner.js", "bridge.js", "assert.js"],
			modules: [
				{
					kind: "test",
					layer: "common",
					module: "vs/base/test/common/strings.test",
				},
				{
					kind: "test",
					layer: "browser",
					module: "vs/base/test/browser/dom.test",
				},
			],
			roots: ["vs/base/test/common", "vs/base/test/browser"],
			schema: 1,
		}),
	);

	assert.equal(manifest.schema, 1);
	assert.equal(manifest.generator, "Rest Test::Stage");
	assert.deepEqual(manifest.roots, [
		"vs/base/test/common",
		"vs/base/test/browser",
	]);
	assert.deepEqual(manifest.harness, [
		"harness.html",
		"runner.js",
		"bridge.js",
		"assert.js",
	]);
	assert.deepEqual(manifest.modules, [
		{
			hosts: null,
			kind: "test",
			layer: "common",
			module: "vs/base/test/common/strings.test",
		},
		{
			hosts: null,
			kind: "test",
			layer: "browser",
			module: "vs/base/test/browser/dom.test",
		},
	]);
	assert.deepEqual(manifest.warnings, []);
});

test("tolerates likely schema-2 field names and string module entries", () => {
	const manifest = parseManifest(
		JSON.stringify({
			generator: "Rest Test::Stage",
			modules: [
				{
					hosts: ["node", "browser"],
					id: "vs/base/test/common/a.test",
					kind: "test",
					layer: "common",
				},
				"vs/base/test/common/b.test.js",
				{ hosts: "node", moduleID: "vs/base/test/node/c.test.ts" },
				{
					host: { browser: true, node: false },
					path: "src/vs/base/test/common/d.test",
				},
				{
					hostEligibility: { node: true },
					module: "vs/base/test/common/e.test",
				},
			],
			roots: "vs/base/test/common",
			schema: "land.test.manifest.v2",
		}),
	);

	assert.equal(manifest.schema, 2);
	assert.deepEqual(manifest.roots, ["vs/base/test/common"]);
	assert.deepEqual(manifest.modules, [
		{
			hosts: ["node", "browser"],
			kind: "test",
			layer: "common",
			module: "vs/base/test/common/a.test",
		},
		{
			hosts: null,
			kind: "test",
			layer: "common",
			module: "vs/base/test/common/b.test",
		},
		{
			hosts: ["node"],
			kind: "test",
			layer: "node",
			module: "vs/base/test/node/c.test",
		},
		{
			hosts: ["browser"],
			kind: "test",
			layer: "common",
			module: "vs/base/test/common/d.test",
		},
		{
			hosts: ["node"],
			kind: "test",
			layer: "common",
			module: "vs/base/test/common/e.test",
		},
	]);
});

test("accepts numeric-string and v-prefixed schema versions", () => {
	assert.equal(
		parseManifest(JSON.stringify({ modules: [], schema: "2" })).schema,
		2,
	);
	assert.equal(
		parseManifest(JSON.stringify({ modules: [], schema: "v1" })).schema,
		1,
	);
});

test("consumes Rest's emitted schema-2 shape with host maps and requirements", () => {
	const manifest = parseManifest(
		JSON.stringify({
			generator: "Rest Test::Stage",
			harness: ["harness.html", "runner.js", "bridge.js", "assert.js"],
			modules: [
				{
					bytes: 1234,
					compiled: true,
					host: {
						browser: false,
						electron: true,
						electronOnly: false,
						node: true,
					},
					kind: "test",
					layer: "common",
					module: "vs/base/test/common/strings.test",
					output: "vs/base/test/common/strings.test.js",
					requirements: {
						css: false,
						electron: false,
						fileAccess: false,
						fixture: false,
						nodeBuiltin: false,
						sinon: true,
						sinonTest: false,
					},
					source: "vs/base/test/common/strings.test.ts",
					status: "compiled",
				},
				{
					bytes: 99,
					compiled: true,
					host: {
						browser: true,
						electron: true,
						electronOnly: false,
						node: false,
					},
					kind: "test",
					layer: "browser",
					module: "vs/base/test/browser/dom.test",
					output: "vs/base/test/browser/dom.test.js",
					requirements: {
						css: false,
						electron: false,
						fileAccess: false,
						fixture: false,
						nodeBuiltin: false,
						sinon: false,
						sinonTest: false,
					},
					source: "vs/base/test/browser/dom.test.ts",
					status: "compiled",
				},
			],
			roots: ["vs/base/test/common", "vs/base/test/browser"],
			schema: 2,
			selector: "vs/base/test/common",
			summary: { browser: 1, node: 1, tests: 2 },
		}),
	);

	assert.equal(manifest.schema, 2);
	assert.equal(manifest.modules.length, 2);
	assert.ok(manifest.modules[0].hosts.includes("node"));
	assert.ok(!manifest.modules[1].hosts.includes("node"));
	assert.deepEqual(nodeEligibility(manifest.modules[0]), {
		applicable: true,
	});

	const browser = nodeEligibility(manifest.modules[1]);
	assert.equal(browser.applicable, false);
	assert.match(browser.reason, /host eligibility excludes the node lane/);
});

test("assumes schema 1 with a warning when schema is missing", () => {
	const manifest = parseManifest(
		JSON.stringify({ modules: ["vs/base/test/common/a.test"] }),
	);

	assert.equal(manifest.schema, 1);
	assert.match(manifest.warnings.join("\n"), /no schema; assuming schema 1/);
});

test("warns and keeps the first duplicate module id", () => {
	const manifest = parseManifest(
		JSON.stringify({
			modules: [
				"vs/base/test/common/a.test",
				"vs/base/test/common/a.test.js",
			],
			schema: 1,
		}),
	);

	assert.equal(manifest.modules.length, 1);
	assert.match(manifest.warnings.join("\n"), /duplicate module id/);
});

test("refuses unknown future schemas and malformed manifests", () => {
	assert.throws(
		() => parseManifest(JSON.stringify({ modules: [], schema: 99 })),
		(error) =>
			error instanceof ManifestError &&
			/unsupported schema/.test(error.message),
	);
	assert.throws(
		() =>
			parseManifest(
				JSON.stringify({
					modules: [],
					schema: "land.test.manifest.v3",
				}),
			),
		(error) =>
			error instanceof ManifestError &&
			/unsupported schema/.test(error.message),
	);
	assert.throws(
		() => parseManifest("{ not json"),
		(error) =>
			error instanceof ManifestError &&
			/manifest parse/.test(error.message),
	);
	assert.throws(
		() => parseManifest(JSON.stringify({ schema: 1 })),
		(error) =>
			error instanceof ManifestError &&
			/no modules array/.test(error.message),
	);
	assert.throws(
		() => parseManifest(JSON.stringify({ modules: [{}], schema: 1 })),
		(error) =>
			error instanceof ManifestError &&
			/has no module id/.test(error.message),
	);
});

test("normalises module ids without losing the vs prefix", () => {
	assert.equal(
		normalizeModuleID("vs/base/test/common/strings.test"),
		"vs/base/test/common/strings.test",
	);
	assert.equal(
		normalizeModuleID("src/vs/base/test/common/strings.test.ts"),
		"vs/base/test/common/strings.test",
	);
	assert.equal(
		normalizeModuleID("./vs\\base\\test\\common\\strings.test.js"),
		"vs/base/test/common/strings.test",
	);
	assert.equal(
		normalizeModuleID("vs/base/test/common/strings.test.d.ts"),
		"vs/base/test/common/strings.test",
	);
	assert.equal(normalizeModuleID(42), "");
	assert.equal(
		toUpstreamTestPath("vs/base/test/common/strings.test"),
		"vs/base/test/common/strings.test.js",
	);
	assert.equal(
		toUpstreamTestPath("base/test/common/strings.test"),
		"vs/base/test/common/strings.test.js",
	);
});

test("derives layers exactly like Rest Test::Stage::Layer", () => {
	assert.equal(deriveLayer("vs/base/test/common/strings.test"), "common");
	assert.equal(deriveLayer("vs/base/test/node/foo.test"), "node");
	assert.equal(deriveLayer("vs/base/test/browser/foo.test"), "browser");
	assert.equal(
		deriveLayer("vs/workbench/test/electron-browser/foo.test"),
		"electron",
	);
	assert.equal(
		deriveLayer("vs/workbench/contrib/x/test/common/foo.test"),
		"common",
	);
	assert.equal(deriveLayer("vs/base/common/strings.test"), "unknown");
});

test("resolves out/vs, its parent, and the land-test directory", () => {
	const root = fs.mkdtempSync(path.join(os.tmpdir(), "land-test-resolve-"));

	try {
		const vs = path.join(root, "vs");
		const manifest = path.join(vs, "land-test", "manifest.json");

		fs.mkdirSync(path.dirname(manifest), { recursive: true });
		fs.writeFileSync(
			manifest,
			JSON.stringify({ modules: [], schema: 1 }),
			"utf8",
		);

		for (const out of [vs, root, path.dirname(manifest)]) {
			const resolved = resolveOut(out);
			assert.equal(resolved.outDir, vs);
			assert.equal(resolved.outRoot, root);
			assert.equal(resolved.manifestPath, manifest);
		}

		assert.throws(
			() => resolveOut(path.join(root, "missing")),
			(error) =>
				error instanceof ManifestError &&
				/test manifest not found/.test(error.message),
		);
	} finally {
		fs.rmSync(root, { force: true, recursive: true });
	}
});

test("package identity skips the upstream VS Code package in favour of the Land package", () => {
	const root = fs.mkdtempSync(path.join(os.tmpdir(), "land-test-identity-"));

	try {
		const compiledRoot = path.join(root, "VSCode");
		const vs = path.join(compiledRoot, "out", "vs");

		fs.mkdirSync(vs, { recursive: true });
		fs.writeFileSync(
			path.join(compiledRoot, "package.json"),
			JSON.stringify({ name: "code-oss-dev", version: "1.152.0" }),
			"utf8",
		);
		fs.writeFileSync(
			path.join(root, "package.json"),
			JSON.stringify({ name: "@codeeditorland/land", version: "0.0.1" }),
			"utf8",
		);

		assert.deepEqual(packageIdentityFor(vs, root), {
			name: "@codeeditorland/land",
			version: "0.0.1",
		});

		// A fixture or Land package beside the tree wins over the repo root.
		fs.writeFileSync(
			path.join(compiledRoot, "package.json"),
			JSON.stringify({ name: "land-test-fixture", version: "1.0.0" }),
			"utf8",
		);
		assert.deepEqual(packageIdentityFor(vs, root), {
			name: "land-test-fixture",
			version: "1.0.0",
		});
	} finally {
		fs.rmSync(root, { force: true, recursive: true });
	}
});

test("moduleFilePath maps vs/... ids into the compiled vs directory and refuses traversal", () => {
	assert.equal(
		moduleFilePath("D:/out/vs", "vs/base/test/common/strings.test"),
		path.join("D:/out/vs", "base", "test", "common", "strings.test.js"),
	);
	assert.equal(
		moduleFilePath("D:/out/vs", "base/test/common/strings.test"),
		path.join("D:/out/vs", "base", "test", "common", "strings.test.js"),
	);
	assert.equal(
		moduleFilePath("D:/out/vs", "vs/../../escape.test"),
		undefined,
	);
	assert.equal(moduleFilePath("D:/out/vs", "vs/C:/escape.test"), undefined);
	assert.equal(moduleFilePath("D:/out/vs", ""), undefined);
});

test("glob matcher understands the upstream exclusion globs", () => {
	const browserGlob = NODE_EXCLUDE_GLOBS[0];

	assert.equal(
		matchesGlob("vs/base/test/browser/dom.test.js", browserGlob),
		true,
	);
	assert.equal(
		matchesGlob(
			"vs/workbench/test/electron-main/main.test.js",
			browserGlob,
		),
		true,
	);
	assert.equal(
		matchesGlob("vs/base/test/common/strings.test.js", browserGlob),
		false,
	);
	assert.equal(
		matchesGlob(
			"vs/platform/environment/test/node/nativeModules.test.js",
			NODE_EXCLUDE_GLOBS[1],
		),
		true,
	);
	assert.equal(
		matchesGlob(
			"vs/base/parts/storage/test/node/storage.test.js",
			NODE_EXCLUDE_GLOBS[2],
		),
		true,
	);
	assert.equal(
		matchesGlob(
			"vs/workbench/contrib/testing/test/common/foo.test.js",
			NODE_EXCLUDE_GLOBS[3],
		),
		true,
	);
	assert.equal(
		matchesGlob("vs/sessions/test/web.test.js", NODE_EXCLUDE_GLOBS[4]),
		true,
	);
	assert.equal(
		matchesGlob("vs/base/test/common/foo.test.js", "**/test/**/*.test.js"),
		true,
	);
	assert.equal(
		matchesGlob("vs/base/test/common/foo.js", "**/test/**/*.test.js"),
		false,
	);
});

test("node eligibility marks browser/electron layers not_applicable with reasons", () => {
	const browser = nodeEligibility({
		hosts: null,
		kind: "test",
		layer: "browser",
		module: "vs/base/test/browser/dom.test",
	});
	assert.equal(browser.applicable, false);
	assert.match(browser.reason, /layer "browser"/);

	const electron = nodeEligibility({
		hosts: null,
		kind: "test",
		layer: "electron",
		module: "vs/workbench/test/electron-browser/main.test",
	});
	assert.equal(electron.applicable, false);
	assert.match(electron.reason, /layer "electron"/);

	const common = nodeEligibility({
		hosts: null,
		kind: "test",
		layer: "common",
		module: "vs/base/test/common/strings.test",
	});
	assert.deepEqual(common, { applicable: true });

	const node = nodeEligibility({
		hosts: null,
		kind: "test",
		layer: "node",
		module: "vs/base/test/node/foo.test",
	});
	assert.deepEqual(node, { applicable: true });
});

test("node eligibility respects explicit host eligibility before the layer heuristic", () => {
	const browserOnly = nodeEligibility({
		hosts: ["browser"],
		kind: "test",
		layer: "common",
		module: "vs/base/test/common/strings.test",
	});
	assert.equal(browserOnly.applicable, false);
	assert.match(browserOnly.reason, /host eligibility excludes the node lane/);

	const nodeAllowed = nodeEligibility({
		hosts: ["node"],
		kind: "test",
		layer: "browser",
		// A manifest may mark a module Node-eligible explicitly even when its
		// layer label is browser; upstream path exclusion globs still win.
		module: "vs/base/test/common/explicitNode.test",
	});
	assert.deepEqual(nodeAllowed, { applicable: true });

	const upstreamGlobStillWins = nodeEligibility({
		hosts: ["node"],
		kind: "test",
		layer: "browser",
		module: "vs/base/test/browser/dom.test",
	});
	assert.equal(upstreamGlobStillWins.applicable, false);
	assert.match(
		upstreamGlobStillWins.reason,
		/excluded by upstream Node runner glob/,
	);

	const universal = nodeEligibility({
		hosts: ["all"],
		kind: "test",
		layer: "common",
		module: "vs/base/test/common/strings.test",
	});
	assert.deepEqual(universal, { applicable: true });

	const none = nodeEligibility({
		hosts: [],
		kind: "test",
		layer: "common",
		module: "vs/base/test/common/strings.test",
	});
	assert.equal(none.applicable, false);
	assert.match(none.reason, /lists no hosts/);
});

test("node eligibility excludes the upstream Node runner's explicit globs and non-test kinds", () => {
	const cases = [
		[
			"vs/platform/environment/test/node/nativeModules.test",
			/nativeModules\.test\.js/,
		],
		["vs/base/parts/storage/test/node/storage.test", /storage\.test\.js/],
		[
			"vs/workbench/contrib/testing/test/common/flaky.test",
			/contrib\/testing\/test/,
		],
		["vs/sessions/test/web.test", /sessions\/test\/web\.test\.js/],
		[
			"vs/base/test/browser/under-common-layer.test",
			/browser\/electron-only path/,
		],
	];

	for (const [moduleID, pattern] of cases) {
		const decision = nodeEligibility({
			hosts: null,
			kind: "test",
			layer: "common",
			module: moduleID,
		});
		assert.equal(decision.applicable, false, moduleID);
		assert.match(decision.reason, pattern, moduleID);
	}

	const fixture = nodeEligibility({
		hosts: null,
		kind: "fixture",
		layer: "common",
		module: "vs/base/test/common/fixture.test",
	});
	assert.equal(fixture.applicable, false);
	assert.match(fixture.reason, /kind "fixture"/);

	const outsideTestGlob = nodeEligibility({
		hosts: null,
		kind: "test",
		layer: "unknown",
		module: "vs/base/common/notATest",
	});
	assert.equal(outsideTestGlob.applicable, false);
	assert.match(outsideTestGlob.reason, /upstream Node test glob/);
});

test("preserves additive build-time-import provenance without changing older manifests", () => {
	const build = {
		artifact: "vs/land-test/test-build.certificate.json",
		certificate: "Land.Certificate/1",
		digest: "a".repeat(64),
		schema: 1,
	};
	const provenance = {
		map: "strings.test.js.map",
		outputSHA256: "c".repeat(64),
		sourceSHA256: "b".repeat(64),
	};
	const manifest = parseManifest(
		JSON.stringify({
			build,
			generator: "Rest Test::Stage",
			modules: [
				{
					kind: "test",
					layer: "common",
					module: "vs/base/test/common/strings.test",
					provenance,
				},
			],
			roots: ["vs/base/test/common"],
			schema: 2,
		}),
	);

	assert.deepEqual(manifest.build, build);
	assert.deepEqual(manifest.modules[0].provenance, provenance);

	const older = parseManifest(
		JSON.stringify({
			generator: "Rest Test::Stage",
			modules: [
				{
					kind: "test",
					layer: "common",
					module: "vs/base/test/common/strings.test",
				},
			],
			schema: 2,
		}),
	);

	assert.equal("build" in older, false);
	assert.equal("provenance" in older.modules[0], false);
});
