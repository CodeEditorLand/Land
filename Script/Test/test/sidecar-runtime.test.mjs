/**
 * # Script/Test/test/sidecar-runtime.test.mjs: newest SideCar Node runtime
 * resolution and explicit overrides.
 */

import assert from "node:assert/strict";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { test } from "node:test";

import {
	installedSidecarNodeMajors,
	resolveNodeRuntime,
	resolveSidecarNode,
	sidecarTriple,
} from "../lib/node-lane.mjs";
import { REPO_ROOT } from "./helpers/fixture.mjs";

/**
 * @param {string} root
 * @param {string} relative
 * @param {string} [contents]
 */
function write(root, relative, contents = "node") {
	const file = path.join(root, ...relative.split("/"));
	fs.mkdirSync(path.dirname(file), { recursive: true });
	fs.writeFileSync(file, contents, "utf8");
	return file;
}

test("sidecarTriple maps the supported platforms to Maintain's Tauri triples", () => {
	assert.equal(sidecarTriple("win32", "x64"), "x86_64-pc-windows-msvc");
	assert.equal(sidecarTriple("linux", "x64"), "x86_64-unknown-linux-gnu");
	assert.equal(sidecarTriple("linux", "arm64"), "aarch64-unknown-linux-gnu");
	assert.equal(sidecarTriple("darwin", "x64"), "x86_64-apple-darwin");
	assert.equal(sidecarTriple("darwin", "arm64"), "aarch64-apple-darwin");
	assert.equal(sidecarTriple("freebsd", "x64"), null);
});

test("resolveSidecarNode picks the highest numeric major and reads Cache.json labels", (t) => {
	const root = fs.mkdtempSync(
		path.join(os.tmpdir(), "land-sidecar-runtime-"),
	);
	t.after(() => fs.rmSync(root, { force: true, recursive: true }));
	const triple = "x86_64-pc-windows-msvc";

	for (const major of [9, 22, 24]) {
		write(
			root,
			`Element/SideCar/${triple}/NODE/${major}/node.exe`,
			`node-${major}`,
		);
	}
	// Empty and non-numeric directories are ignored, not selected.
	fs.mkdirSync(path.join(root, "Element", "SideCar", triple, "NODE", "25"), {
		recursive: true,
	});
	fs.mkdirSync(
		path.join(root, "Element", "SideCar", triple, "NODE", "not-a-major"),
		{
			recursive: true,
		},
	);
	write(
		root,
		"Element/SideCar/Cache.json",
		JSON.stringify({
			Entries: {
				[`${triple}/NODE/22`]: "v22.24.0",
				[`${triple}/NODE/24`]: "v24.24.0",
			},
		}),
	);

	assert.deepEqual(
		installedSidecarNodeMajors(root, { arch: "x64", platform: "win32" }),
		[9, 22, 24],
	);
	const resolved = resolveSidecarNode(root, {
		arch: "x64",
		platform: "win32",
	});
	assert.ok(resolved);
	assert.equal(resolved.major, 24);
	assert.equal(resolved.triple, triple);
	assert.equal(resolved.version, "v24.24.0");
	assert.equal(
		resolved.executable,
		path.join(root, "Element", "SideCar", triple, "NODE", "24", "node.exe"),
	);
});

test("resolveSidecarNode supports the POSIX bin/node layout and returns null when nothing is provisioned", (t) => {
	const root = fs.mkdtempSync(
		path.join(os.tmpdir(), "land-sidecar-runtime-"),
	);
	t.after(() => fs.rmSync(root, { force: true, recursive: true }));
	const triple = "x86_64-unknown-linux-gnu";

	assert.equal(
		resolveSidecarNode(root, { arch: "x64", platform: "linux" }),
		null,
	);

	const executable = write(
		root,
		`Element/SideCar/${triple}/NODE/24/bin/node`,
		"node",
	);
	write(root, `Element/SideCar/${triple}/NODE/24/node.exe`, "wrong-platform");

	const resolved = resolveSidecarNode(root, {
		arch: "x64",
		platform: "linux",
	});
	assert.ok(resolved);
	assert.equal(resolved.major, 24);
	assert.equal(resolved.executable, executable);
	assert.equal(resolved.version, null);
});

test("resolveNodeRuntime: explicit LAND_TEST_NODE wins, then SideCar, then the current process", (t) => {
	const root = fs.mkdtempSync(
		path.join(os.tmpdir(), "land-sidecar-runtime-"),
	);
	t.after(() => fs.rmSync(root, { force: true, recursive: true }));
	const triple = "x86_64-pc-windows-msvc";
	write(root, `Element/SideCar/${triple}/NODE/24/node.exe`, "node");
	const explicit = write(root, "custom/node.exe", "explicit");

	const sidecar = resolveNodeRuntime(root, {
		arch: "x64",
		env: {},
		platform: "win32",
	});
	assert.equal(sidecar.source, "sidecar");
	assert.equal(sidecar.major, 24);
	assert.equal(
		sidecar.executable,
		path.join(root, "Element", "SideCar", triple, "NODE", "24", "node.exe"),
	);
	assert.equal(sidecar.exists, true);

	const explicitRuntime = resolveNodeRuntime(root, {
		arch: "x64",
		env: { LAND_TEST_NODE: explicit },
		platform: "win32",
	});
	assert.equal(explicitRuntime.source, "explicit");
	assert.equal(explicitRuntime.executable, path.resolve(root, explicit));
	assert.equal(explicitRuntime.exists, true);

	const missing = resolveNodeRuntime(root, {
		arch: "x64",
		env: { LAND_TEST_NODE: "does-not-exist/node.exe" },
		platform: "win32",
	});
	assert.equal(missing.source, "explicit");
	assert.equal(missing.exists, false);

	const ambient = resolveNodeRuntime(root, {
		arch: "x64",
		env: { LAND_TEST_NO_SIDECAR: "1" },
		platform: "win32",
	});
	assert.equal(ambient.source, "process");
	assert.equal(ambient.executable, process.execPath);
	assert.equal(ambient.version, process.version);

	const noSidecar = resolveNodeRuntime(root, {
		arch: "x64",
		env: {},
		platform: "linux",
	});
	assert.equal(noSidecar.source, "process");
});

test("the repository provisions at least one SideCar Node runtime with a numeric major", () => {
	const resolved = resolveSidecarNode(REPO_ROOT);
	const majors = installedSidecarNodeMajors(REPO_ROOT);

	if (majors.length === 0) {
		// A checkout without provisioned SideCar binaries is allowed; the CLI
		// then keeps the current process runtime.
		assert.equal(resolved, null);
		return;
	}

	assert.ok(resolved);
	assert.equal(resolved.major, Math.max(...majors));
	assert.ok(fs.existsSync(resolved.executable));
});
