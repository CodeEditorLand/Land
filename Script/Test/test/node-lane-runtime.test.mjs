import assert from "node:assert/strict";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { test } from "node:test";

import { parseManifest } from "../lib/manifest.mjs";
import { prepareFixtureRoot, runNodeLane } from "../lib/node-lane.mjs";
import { makeFixture, REPO_ROOT, runCLI, SOURCES } from "./helpers/fixture.mjs";

/**
 * @param {string} root
 * @param {string} relative
 * @param {string} contents
 */
function writeFile(root, relative, contents) {
	const file = path.join(root, ...relative.split("/"));
	fs.mkdirSync(path.dirname(file), { recursive: true });
	fs.writeFileSync(file, contents, "utf8");
}

/**
 * Build a tiny upstream-shaped staged tree:
 * `<root>/out/vs/...` (real compiled out paths), `<root>/node_modules`
 * (product packages only), `<root>/test-runtime.json`,
 * `<root>/test-runtime/node_modules` (test-only packages) and `<root>/src`.
 *
 * @param {{ files: Record<string, string>, modules: Array<Record<string, unknown>>, runtime?: Record<string, unknown>, productModules?: Record<string, string>, runtimeModules?: Record<string, string>, srcFiles?: Record<string, string> }} options
 */
function makeUpstreamFixture(options) {
	const root = fs.mkdtempSync(path.join(os.tmpdir(), "land-test-runtime-"));
	const outDir = path.join(root, "out", "vs");
	writeFile(
		root,
		"package.json",
		JSON.stringify({
			name: "code-oss-dev",
			type: "module",
			version: "1.0.0",
		}),
	);
	writeFile(
		root,
		"product.json",
		JSON.stringify({ nameShort: "Code - OSS" }),
	);

	for (const [relative, contents] of Object.entries(options.files)) {
		writeFile(outDir, relative, contents);
	}

	for (const [relative, contents] of Object.entries(
		options.productModules ?? {},
	)) {
		writeFile(path.join(root, "node_modules"), relative, contents);
	}

	for (const [relative, contents] of Object.entries(
		options.runtimeModules ?? {},
	)) {
		writeFile(
			path.join(root, "test-runtime", "node_modules"),
			relative,
			contents,
		);
	}

	for (const [relative, contents] of Object.entries(options.srcFiles ?? {})) {
		writeFile(path.join(root, "src"), relative, contents);
	}

	const runtime = options.runtime ?? {
		fixtures: { files: [], root: "src" },
		generator: "Rest Test::Stage",
		modules: {
			entries: Object.keys(options.runtimeModules ?? {}).filter(
				(name) => !name.startsWith("@") || name.split("/").length === 2,
			),
			packages: [],
			root: "test-runtime/node_modules",
		},
		schema: 1,
		unavailable: {},
	};

	fs.writeFileSync(
		path.join(root, "test-runtime.json"),
		`${JSON.stringify(runtime, null, 2)}\n`,
		"utf8",
	);

	const manifestPath = path.join(outDir, "land-test", "manifest.json");
	fs.mkdirSync(path.dirname(manifestPath), { recursive: true });
	fs.writeFileSync(
		manifestPath,
		`${JSON.stringify(
			{
				generator: "Rest Test::Stage",
				modules: options.modules,
				roots: ["vs/base/test/common"],
				schema: 2,
			},
			null,
			2,
		)}\n`,
		"utf8",
	);

	return {
		root,
		outDir,
		outRoot: path.join(root, "out"),
		manifestPath,
		cleanup() {
			fs.rmSync(root, { force: true, recursive: true });
		},
	};
}

test("manifest: runtime is preserved when present and omitted when absent", () => {
	const parsed = parseManifest(
		JSON.stringify({
			generator: "Rest Test::Stage",
			modules: [
				{
					kind: "test",
					layer: "common",
					module: "vs/base/test/common/plain.test",
					runtime: { available: true },
				},
				{
					kind: "test",
					layer: "common",
					module: "vs/base/test/common/missingPkg.test",
					runtime: {
						available: false,
						reason: "test-only package `asar` (^3.0.3) is not staged: not found in pnpm store",
					},
				},
				{
					kind: "test",
					layer: "common",
					module: "vs/base/test/common/legacy.test",
				},
			],
			roots: ["vs/base/test/common"],
			schema: 2,
		}),
	);

	assert.deepEqual(parsed.modules[0].runtime, { available: true });
	assert.deepEqual(parsed.modules[1].runtime, {
		available: false,
		reason: "test-only package `asar` (^3.0.3) is not staged: not found in pnpm store",
	});
	assert.equal("runtime" in parsed.modules[2], false);
});

test("node lane: runtime.available=false modules are not_applicable with the staged reason and never loaded", (t) => {
	const fixture = makeFixture({
		files: {
			"vs/base/test/common/pass.test": SOURCES.pass,
			"vs/base/test/common/runtimeMissing.test":
				'throw new Error("runtime-unavailable module must not be loaded");',
		},
		modules: [
			{
				kind: "test",
				layer: "common",
				module: "vs/base/test/common/pass.test",
				runtime: { available: true },
			},
			{
				kind: "test",
				layer: "common",
				module: "vs/base/test/common/runtimeMissing.test",
				runtime: {
					available: false,
					reason: "test-only package `@anthropic-ai/claude-agent-sdk` (0.3.341) is not staged: not found in pnpm store",
				},
			},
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
	]);

	assert.equal(result.status, 0, result.stderr);
	assert.ok(result.report, result.stderr);
	assert.equal(result.report.ok, true);
	assert.deepEqual(result.report.errors, []);
	assert.equal(result.report.totals.passed, 2);
	assert.equal(result.report.totals.passedModules, 1);
	assert.equal(result.report.totals.notApplicable, 1);
	assert.equal(result.report.totals.failedModules, 0);

	const byModule = Object.fromEntries(
		result.report.modules.map((module) => [module.module, module]),
	);

	assert.equal(byModule["vs/base/test/common/pass.test"].state, "passed");
	const missing = byModule["vs/base/test/common/runtimeMissing.test"];
	assert.equal(missing.state, "not_applicable");
	assert.match(
		missing.reason,
		/test-only package `@anthropic-ai\/claude-agent-sdk`/,
	);
	assert.match(missing.reason, /not staged/);
	assert.deepEqual(missing.failures, []);
});

test("fixture root: curated test-runtime fixtures overlay the upstream src scratch without mutating upstream", (t) => {
	const fixture = makeFixture({
		files: {
			"vs/base/test/common/snapshot.js": "export {};\n",
			"vs/editor/test/node/diffing/fixtures.test.js":
				"// upstream marker\n",
			"vs/platform/telemetry/test/common/telemetryUtils.test.js":
				"// upstream marker\n",
		},
		modules: [],
	});
	t.after(() => fixture.cleanup());

	const overlayContents = "<!-- staged runtime callback fixture -->\n";
	writeFile(
		fixture.root,
		"src/vs/code/browser/workbench/callback.html",
		overlayContents,
	);
	writeFile(
		fixture.root,
		"test-runtime.json",
		JSON.stringify({
			fixtures: {
				files: ["vs/code/browser/workbench/callback.html"],
				root: "src",
			},
			generator: "Rest Test::Stage",
			modules: {
				entries: [],
				packages: [],
				root: "test-runtime/node_modules",
			},
			schema: 1,
			unavailable: {},
		}),
	);

	const upstreamCallback = path.join(
		REPO_ROOT,
		"Dependency",
		"Microsoft",
		"Dependency",
		"Editor",
		"src",
		"vs",
		"code",
		"browser",
		"workbench",
		"callback.html",
	);
	const upstreamBefore = fs.existsSync(upstreamCallback)
		? fs.readFileSync(upstreamCallback, "utf8")
		: null;

	const prepared = prepareFixtureRoot({
		outDir: fixture.vsDir,
		outRoot: fixture.root,
		repoRoot: REPO_ROOT,
	});
	t.after(() => prepared.cleanup());

	const stagedCallback = path.join(
		prepared.srcDir,
		"vs",
		"code",
		"browser",
		"workbench",
		"callback.html",
	);

	assert.equal(fs.readFileSync(stagedCallback, "utf8"), overlayContents);
	assert.equal(prepared.overlayedFixtures, 1);
	// A sibling from the materialised directory is still visible through the
	// scratch tree (the linked upstream workbench directory was not lost).
	const workbenchDir = path.dirname(stagedCallback);
	assert.ok(
		fs.readdirSync(workbenchDir).some((name) => name !== "callback.html"),
		"upstream siblings must remain visible beside the overlay file",
	);
	// A file elsewhere in the linked upstream source tree remains visible.
	assert.ok(
		fs.existsSync(
			path.join(prepared.srcDir, "vs", "base", "common", "uri.ts"),
		),
	);
	if (upstreamBefore !== null) {
		assert.equal(fs.readFileSync(upstreamCallback, "utf8"), upstreamBefore);
		assert.notEqual(upstreamBefore, overlayContents);
	}
});

test("fixture root: node_modules merges product and test-runtime packages, runtime overrides same-name packages, scopes are preserved", (t) => {
	const fixture = makeFixture({ modules: [] });
	t.after(() => fixture.cleanup());

	writeFile(
		fixture.root,
		"node_modules/product-only/index.js",
		"export default 'product';\n",
	);
	writeFile(
		fixture.root,
		"node_modules/jschardet/package.json",
		JSON.stringify({ name: "jschardet", version: "4.1.0" }),
	);
	writeFile(
		fixture.root,
		"node_modules/jschardet/index.js",
		"export default 'product-jschardet-4.1.0';\n",
	);
	writeFile(
		fixture.root,
		"node_modules/@vscode/copilot-api/package.json",
		JSON.stringify({ name: "@vscode/copilot-api", version: "1.0.0" }),
	);
	writeFile(
		fixture.root,
		"node_modules/@vscode/copilot-api/index.js",
		"export default 'copilot-api';\n",
	);
	writeFile(
		fixture.root,
		"node_modules/@vscode/diff/package.json",
		JSON.stringify({ name: "@vscode/diff", version: "0.0.1-product" }),
	);
	writeFile(
		fixture.root,
		"node_modules/@vscode/diff/dist/index.js",
		"export default 'product-diff';\n",
	);
	writeFile(
		fixture.root,
		"test-runtime/node_modules/@vscode/diff/package.json",
		JSON.stringify({ name: "@vscode/diff", version: "0.0.2-184" }),
	);
	writeFile(
		fixture.root,
		"test-runtime/node_modules/@vscode/diff/dist/index.js",
		"export default 'runtime-diff';\n",
	);
	writeFile(
		fixture.root,
		"test-runtime/node_modules/jschardet/package.json",
		JSON.stringify({ name: "jschardet", version: "3.1.4" }),
	);
	writeFile(
		fixture.root,
		"test-runtime/node_modules/jschardet/index.js",
		"export default 'runtime-jschardet-3.1.4';\n",
	);
	writeFile(
		fixture.root,
		"test-runtime/node_modules/runtime-only/index.js",
		"export default 'runtime';\n",
	);
	writeFile(
		fixture.root,
		"test-runtime.json",
		JSON.stringify({
			fixtures: { files: [], root: "src" },
			generator: "Rest Test::Stage",
			modules: {
				entries: ["@vscode/diff", "jschardet", "runtime-only"],
				packages: [],
				root: "test-runtime/node_modules",
			},
			schema: 1,
			unavailable: {},
		}),
	);

	const prepared = prepareFixtureRoot({
		outDir: fixture.vsDir,
		outRoot: fixture.root,
		repoRoot: REPO_ROOT,
	});
	t.after(() => prepared.cleanup());

	const nodeModules = prepared.fixtureNodeModules;
	const vscodeScope = path.join(nodeModules, "@vscode");

	assert.equal(
		fs.lstatSync(vscodeScope).isSymbolicLink(),
		false,
		"@vscode must be a real merged scope directory",
	);
	assert.ok(fs.existsSync(path.join(vscodeScope, "copilot-api", "index.js")));
	assert.equal(
		fs.readFileSync(
			path.join(vscodeScope, "diff", "dist", "index.js"),
			"utf8",
		),
		"export default 'runtime-diff';\n",
		"runtime @vscode/diff must override the product package in the same scope",
	);
	assert.equal(
		JSON.parse(
			fs.readFileSync(
				path.join(vscodeScope, "diff", "package.json"),
				"utf8",
			),
		).version,
		"0.0.2-184",
	);
	assert.equal(
		fs.readFileSync(
			path.join(nodeModules, "jschardet", "index.js"),
			"utf8",
		),
		"export default 'runtime-jschardet-3.1.4';\n",
		"runtime jschardet 3.1.4 must override the product-staged 4.1.0",
	);
	assert.equal(
		JSON.parse(
			fs.readFileSync(
				path.join(nodeModules, "jschardet", "package.json"),
				"utf8",
			),
		).version,
		"3.1.4",
	);
	assert.ok(
		fs.existsSync(path.join(nodeModules, "product-only", "index.js")),
	);
	assert.ok(
		fs.existsSync(path.join(nodeModules, "runtime-only", "index.js")),
	);
	// Replacing the fixture-root link must never delete the staged product
	// package it overrode.
	assert.equal(
		JSON.parse(
			fs.readFileSync(
				path.join(
					fixture.root,
					"node_modules",
					"jschardet",
					"package.json",
				),
				"utf8",
			),
		).version,
		"4.1.0",
	);
	assert.equal(
		fs.readFileSync(
			path.join(
				fixture.root,
				"node_modules",
				"@vscode",
				"diff",
				"dist",
				"index.js",
			),
			"utf8",
		),
		"export default 'product-diff';\n",
	);
});

test("node lane: bare ESM and CJS imports from real staged out paths fall back to test-runtime/node_modules", async (t) => {
	const fixture = makeUpstreamFixture({
		files: {
			"base/test/common/runtimeImport.test.js": `import assert from "node:assert/strict";
import { createRequire } from "node:module";
import runtimeEsm from "runtime-esm-pkg";
import productValue from "product-pkg";

const require = createRequire(import.meta.url);
const runtimeCjs = require("runtime-cjs-pkg");

suite("runtime resolver", () => {
	test("resolves ESM and CJS bare imports from a real staged out path", () => {
		assert.equal(runtimeEsm.value, "esm-ok");
		assert.equal(runtimeCjs.value, "cjs-ok");
		assert.equal(productValue, "product-ok");
	});
});
`,
		},
		modules: [
			{
				kind: "test",
				layer: "common",
				module: "vs/base/test/common/runtimeImport.test",
				runtime: { available: true },
			},
		],
		productModules: {
			"product-pkg/index.js": 'export default "product-ok";\n',
			"product-pkg/package.json": JSON.stringify({
				exports: "./index.js",
				name: "product-pkg",
				type: "module",
				version: "1.0.0",
			}),
		},
		runtimeModules: {
			"runtime-cjs-pkg/index.cjs":
				'module.exports = { value: "cjs-ok" };\n',
			"runtime-cjs-pkg/package.json": JSON.stringify({
				main: "index.cjs",
				name: "runtime-cjs-pkg",
				version: "1.0.0",
			}),
			"runtime-esm-pkg/index.js": 'export default { value: "esm-ok" };\n',
			"runtime-esm-pkg/package.json": JSON.stringify({
				exports: "./index.js",
				name: "runtime-esm-pkg",
				type: "module",
				version: "1.0.0",
			}),
		},
	});
	t.after(() => fixture.cleanup());

	const result = await runNodeLane({
		cwd: process.cwd(),
		grep: null,
		includeTests: false,
		modules: [],
		out: fixture.outDir,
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
			failures: result.report.modules[0]?.failures,
		}),
	);
	assert.equal(result.report.ok, true);
	assert.equal(result.report.totals.passed, 1);
	assert.equal(result.report.totals.failed, 0);
	assert.equal(result.report.modules[0].state, "passed");
	assert.deepEqual(result.report.errors, []);
});

test("node lane: a CJS product package under staged node_modules resolves its test-runtime dependency", async (t) => {
	const fixture = makeUpstreamFixture({
		files: {
			"base/test/common/productCjsParent.test.js": `import assert from "node:assert/strict";
import productValue from "product-cjs-parent";
import productEsmValue from "product-esm-parent";

suite("product package runtime deps", () => {
	test("CJS and ESM product packages under staged node_modules resolve test-runtime deps", () => {
		assert.equal(productValue, "cjs-parent-ok:runtime-cjs-dep-ok");
		assert.equal(productEsmValue, "esm-parent-ok:runtime-esm-dep-ok");
	});
});
`,
		},
		modules: [
			{
				kind: "test",
				layer: "common",
				module: "vs/base/test/common/productCjsParent.test",
				runtime: { available: true },
			},
		],
		productModules: {
			"product-cjs-parent/index.cjs":
				'const dep = require("runtime-cjs-dep"); module.exports = `cjs-parent-ok:${dep.value}`;\n',
			"product-cjs-parent/package.json": JSON.stringify({
				main: "index.cjs",
				name: "product-cjs-parent",
				version: "1.0.0",
			}),
			"product-esm-parent/index.js":
				'import dep from "runtime-esm-dep"; export default `esm-parent-ok:${dep.value}`;\n',
			"product-esm-parent/package.json": JSON.stringify({
				exports: "./index.js",
				name: "product-esm-parent",
				type: "module",
				version: "1.0.0",
			}),
		},
		runtimeModules: {
			"runtime-cjs-dep/index.cjs":
				'module.exports = { value: "runtime-cjs-dep-ok" };\n',
			"runtime-cjs-dep/package.json": JSON.stringify({
				main: "index.cjs",
				name: "runtime-cjs-dep",
				version: "1.0.0",
			}),
			"runtime-esm-dep/index.js":
				'export default { value: "runtime-esm-dep-ok" };\n',
			"runtime-esm-dep/package.json": JSON.stringify({
				exports: "./index.js",
				name: "runtime-esm-dep",
				type: "module",
				version: "1.0.0",
			}),
		},
	});
	t.after(() => fixture.cleanup());

	const result = await runNodeLane({
		cwd: process.cwd(),
		grep: null,
		includeTests: false,
		modules: [],
		out: fixture.outDir,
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
			failures: result.report.modules[0]?.failures,
		}),
	);
	assert.equal(result.report.ok, true);
	assert.equal(result.report.totals.passed, 1);
	assert.equal(result.report.totals.failed, 0);
	assert.equal(result.report.modules[0].state, "passed");
	assert.deepEqual(result.report.errors, []);
});
