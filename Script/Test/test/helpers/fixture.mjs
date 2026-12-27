/**
 * # Script/Test/test/helpers/fixture.mjs: tiny temporary staged-tree fixtures
 *
 * Builds a throwaway `<tmp>/vs/land-test/manifest.json` plus compiled-looking
 * `.js` fixture modules (ESM, because the temp package.json declares
 * `"type": "module"`), so the runner self-tests need no Land build.
 */

import { spawnSync } from "node:child_process";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { fileURLToPath } from "node:url";

export const REPO_ROOT = path.resolve(
	fileURLToPath(new URL("../../../..", import.meta.url)),
);
export const RUNNER = path.join(REPO_ROOT, "Script", "Test", "run.mjs");

/**
 * @param {{
 *   modules?: Array<string | Record<string, unknown>>,
 *   files?: Record<string, string>,
 *   manifest?: Record<string, unknown>,
 *   manifestText?: string,
 *   schema?: number,
 *   packageJSON?: Record<string, unknown>,
 *   sourceAssets?: Record<string, string>,
 * }} [options]
 */
export function makeFixture(options = {}) {
	const root = fs.mkdtempSync(path.join(os.tmpdir(), "land-test-runner-"));
	const vsDir = path.join(root, "vs");
	const manifestPath = path.join(vsDir, "land-test", "manifest.json");

	fs.mkdirSync(path.dirname(manifestPath), { recursive: true });
	fs.writeFileSync(
		path.join(root, "package.json"),
		JSON.stringify(
			{
				name: "land-test-fixture",
				version: "1.0.0",
				type: "module",
				private: true,
				...options.packageJSON,
			},
			null,
			2,
		),
		"utf8",
	);

	for (const [moduleID, source] of Object.entries(options.files ?? {})) {
		const relative = moduleID
			.replace(/^vs\//, "")
			.replace(/\.(?:js|ts)$/, "");
		const file = path.join(vsDir, ...relative.split("/")) + ".js";

		fs.mkdirSync(path.dirname(file), { recursive: true });
		fs.writeFileSync(file, source, "utf8");
	}

	// Optional upstream-like `src/` tree beside the compiled `vs/` tree, used
	// by tests for the Node lane's fixture-root (snapshots / diffing fixtures).
	for (const [relative, source] of Object.entries(
		options.sourceAssets ?? {},
	)) {
		const file = path.join(root, "src", ...relative.split("/"));

		fs.mkdirSync(path.dirname(file), { recursive: true });
		fs.writeFileSync(file, source, "utf8");
	}

	if (options.manifestText !== undefined) {
		fs.writeFileSync(manifestPath, options.manifestText, "utf8");
	} else {
		const manifest = {
			schema: options.schema ?? 1,
			generator: "Script/Test self-test fixture",
			roots: ["vs/base/test/common"],
			harness: [],
			modules: options.modules ?? [],
			...options.manifest,
		};

		fs.writeFileSync(
			manifestPath,
			`${JSON.stringify(manifest, null, 2)}\n`,
			"utf8",
		);
	}

	return {
		root,
		vsDir,
		manifestPath,
		reportPath: path.join(root, "report.json"),
		cleanup() {
			fs.rmSync(root, { force: true, recursive: true });
		},
	};
}

/**
 * Run the real CLI against a fixture and read its report.
 *
 * @param {ReturnType<typeof makeFixture>} fixture
 * @param {string[]} args
 * @param {{ cwd?: string, env?: Record<string, string | undefined> }} [options]
 */
export function runCLI(fixture, args, options = {}) {
	const jsonIndex = args.indexOf("--json");
	const reportPath =
		jsonIndex >= 0 && args[jsonIndex + 1] && args[jsonIndex + 1] !== "-"
			? args[jsonIndex + 1]
			: fixture.reportPath;
	const result = spawnSync(process.execPath, [RUNNER, ...args], {
		cwd: options.cwd ?? REPO_ROOT,
		encoding: "utf8",
		env: { ...process.env, ...(options.env ?? {}) },
		timeout: 120_000,
	});

	let report = null;

	if (fs.existsSync(reportPath)) {
		try {
			report = JSON.parse(fs.readFileSync(reportPath, "utf8"));
		} catch {
			report = null;
		}
	}

	return {
		report,
		reportPath,
		signal: result.signal,
		status: result.status,
		stderr: result.stderr ?? "",
		stdout: result.stdout ?? "",
	};
}

/** Common tiny fixture sources. */
export const SOURCES = {
	fail: `import assert from "node:assert/strict";

suite("fail suite", () => {
	test("passes before failure", () => {
		assert.ok(true);
	});

	test("fails as expected", () => {
		assert.equal(1, 2, "one is not two");
	});
});
`,
	globals: `import assert from "node:assert/strict";
import os from "node:os";
import path from "node:path";

suite("upstream globals", () => {
	test("installs the upstream Node runner globals", async () => {
		assert.equal(typeof globalThis._VSCODE_FILE_ROOT, "string");
		assert.equal(typeof globalThis._VSCODE_PRODUCT_JSON, "object");
		assert.equal(typeof globalThis._VSCODE_PACKAGE_JSON, "object");

		for (const name of [
			"__readFileInTests",
			"__writeFileInTests",
			"__readDirInTests",
			"__unlinkInTests",
			"__mkdirPInTests",
		]) {
			assert.equal(typeof globalThis[name], "function", name);
		}

		const dir = path.join(os.tmpdir(), "land-test-globals-" + process.pid + "-" + Date.now());
		const file = path.join(dir, "probe.txt");

		await globalThis.__mkdirPInTests(dir);
		await globalThis.__writeFileInTests(file, "probe");
		assert.equal(await globalThis.__readFileInTests(file), "probe");
		assert.deepEqual(await globalThis.__readDirInTests(dir), ["probe.txt"]);
		await globalThis.__unlinkInTests(file);
		assert.deepEqual(await globalThis.__readDirInTests(dir), []);
	});
});
`,
	grep: `suite("grep suite", () => {
	test("needle alpha", () => {});

	test("other beta", () => {});
});
`,
	hookFailure: `suite("hook failure suite", () => {
	suiteSetup(() => {
		throw new Error("hook boom");
	});

	test("never runs because the hook failed", () => {});
});
`,
	loadError: `throw new Error("fixture load boom");
`,
	pass: `import assert from "node:assert/strict";

suite("pass suite", () => {
	test("passes one", () => {
		assert.equal(1 + 1, 2);
	});

	test("passes two", () => {
		assert.ok(true);
	});
});
`,
	pending: `suite("pending suite", () => {
	test("pending without function");

	test.skip("pending via skip", () => {});

	test("pending via this.skip", function () {
		this.skip();
	});
});
`,
};
