import assert from "node:assert/strict";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { test } from "node:test";

import { runNodeLane, withWorkingDirectory } from "../lib/node-lane.mjs";
import { makeFixture, REPO_ROOT } from "./helpers/fixture.mjs";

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
 * @param {string} moduleID
 */
function mod(moduleID) {
	return { kind: "test", layer: "common", module: moduleID };
}

test("node lane: each module runs with cwd at the prepared fixture root and cwd is restored after pass, failure, and load error", async (t) => {
	const fixture = makeFixture({
		files: {
			"vs/base/test/common/cwdFail.test": `import assert from "node:assert/strict";

suite("fixture cwd failure", () => {
	test("fails while cwd is the fixture root", () => {
		assert.ok(process.cwd().length > 0);
		assert.equal(1, 2, "expected failure");
	});
});
`,
			"vs/base/test/common/cwdLoadError.test": `throw new Error("cwd load boom at " + process.cwd());
`,
			"vs/base/test/common/cwdPass.test": `import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

suite("fixture cwd", () => {
	test("sees the prepared fixture root as process.cwd() with src/build/resources/out links", () => {
		const fixtureRoot = path.resolve(fileURLToPath(new URL("..", globalThis._VSCODE_FILE_ROOT)));

		assert.equal(process.cwd(), fixtureRoot);
		for (const name of ["src", "build", "resources", "out", ".build"]) {
			assert.ok(fs.existsSync(path.join(process.cwd(), name)), name + " must exist under cwd");
		}
		assert.ok(fs.existsSync(path.join(process.cwd(), "src", "vs")), "src scratch tree must be visible from cwd");
		assert.ok(fs.existsSync(path.join(process.cwd(), "src", "vs", "base", "test", "common", "cwd-asset.txt")));
		assert.ok(fs.existsSync(path.join(process.cwd(), "resources", "server", "cwd-marker.txt")));
	});
});
`,
		},
		modules: [
			mod("vs/base/test/common/cwdPass.test"),
			mod("vs/base/test/common/cwdFail.test"),
			mod("vs/base/test/common/cwdLoadError.test"),
		],
		sourceAssets: {
			"vs/base/test/common/cwd-asset.txt": "asset\n",
		},
	});
	t.after(() => fixture.cleanup());

	// The fixture root exposes the staged repo-root resources/ directory.
	writeFile(fixture.root, "resources/server/cwd-marker.txt", "marker\n");

	const originalCWD = process.cwd();

	const passResult = await runNodeLane({
		cwd: originalCWD,
		grep: null,
		includeTests: false,
		modules: ["vs/base/test/common/cwdPass.test"],
		out: fixture.vsDir,
		repoRoot: REPO_ROOT,
		reporter: "none",
		timeout: 5000,
		variant: null,
	});

	assert.equal(
		passResult.exitCode,
		0,
		JSON.stringify(passResult.report.errors) +
			JSON.stringify(passResult.report.modules[0]?.failures),
	);
	assert.equal(passResult.report.totals.passed, 1);
	assert.equal(
		process.cwd(),
		originalCWD,
		"cwd must be restored after a passing module",
	);

	const failResult = await runNodeLane({
		cwd: originalCWD,
		grep: null,
		includeTests: false,
		modules: ["vs/base/test/common/cwdFail.test"],
		out: fixture.vsDir,
		repoRoot: REPO_ROOT,
		reporter: "none",
		timeout: 5000,
		variant: null,
	});

	assert.equal(failResult.exitCode, 1);
	assert.equal(failResult.report.totals.failed, 1);
	assert.equal(
		process.cwd(),
		originalCWD,
		"cwd must be restored after a failing module",
	);

	const loadResult = await runNodeLane({
		cwd: originalCWD,
		grep: null,
		includeTests: false,
		modules: ["vs/base/test/common/cwdLoadError.test"],
		out: fixture.vsDir,
		repoRoot: REPO_ROOT,
		reporter: "none",
		timeout: 5000,
		variant: null,
	});

	assert.equal(loadResult.exitCode, 1);
	assert.equal(loadResult.report.totals.errorModules, 1);
	assert.match(
		loadResult.report.modules[0].failures[0].message,
		/cwd load boom at .*land-test-root-/,
	);
	assert.equal(
		process.cwd(),
		originalCWD,
		"cwd must be restored after a module load error",
	);
});

test("withWorkingDirectory restores the previous cwd when the callback throws", async () => {
	const originalCWD = process.cwd();
	const target = fs.mkdtempSync(path.join(os.tmpdir(), "land-test-cwd-"));

	try {
		await assert.rejects(
			withWorkingDirectory(target, () => {
				assert.equal(process.cwd(), target);
				throw new Error("callback boom");
			}),
			/callback boom/,
		);
		assert.equal(process.cwd(), originalCWD);
	} finally {
		fs.rmSync(target, { force: true, recursive: true });
	}
});
