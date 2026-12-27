import assert from "node:assert/strict";
import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import os from "node:os";
import path from "node:path";
import { test } from "node:test";
import {
	buildCapability,
	indexTauriCommands,
	parseGenerateHandler,
	parseMimeRows,
	parsePermissionReference,
	parsePermissionsToml,
	renderPermissionsToml,
	renderTauriSecurityRust,
	REPO_ROOT,
	scanWebviewSource,
	validateCapabilityPermissions,
	validateCsp,
	validateMimeRows,
	validateRepository,
} from "../../TauriSurface.mjs";

test("parseGenerateHandler keeps cfg-gated entries and skips comments", () => {
	const source = [
		"Builder.invoke_handler(tauri::generate_handler![",
		"\tcrate::A::First,",
		"\t// a comment",
		'\t#[cfg(feature = "DebugREPL")]',
		"\tcrate::B::DebugREPLResult,",
		"\tsuper::Frame::FrameCommand,",
		"]).build(ctx);",
	].join("\n");
	const commands = parseGenerateHandler(source);
	assert.deepEqual(
		commands.map((command) => [command.fn, command.cfg]),
		[
			["First", []],
			["DebugREPLResult", ["DebugREPL"]],
			["FrameCommand", []],
		],
	);
});

test("indexTauriCommands resolves rename and #[command] aliases", () => {
	const directory = mkdtempSync(path.join(os.tmpdir(), "land-tauri-surface-"));
	try {
		writeFileSync(
			path.join(directory, "Commands.rs"),
			[
				'#[tauri::command(rename = "MountainChannelFrame")]',
				"pub(super) async fn MountainChannelFrameCommand() {}",
				"#[command]",
				"/// Doc comment between attribute and fn.",
				"pub fn TreeCommand() {}",
				'#[tauri::command(rename_all = "camelCase")]',
				"pub fn Plain() {}",
			].join("\n"),
		);
		const index = indexTauriCommands(directory);
		assert.equal(index.get("MountainChannelFrameCommand")[0].wire, "MountainChannelFrame");
		assert.equal(index.get("TreeCommand")[0].wire, "TreeCommand");
		assert.equal(index.get("Plain")[0].wire, "Plain");
	} finally {
		rmSync(directory, { recursive: true, force: true });
	}
});

test("permissions render is deterministic and round-trips", () => {
	const commands = [
		{ wire: "Zeta" },
		{ wire: "Alpha" },
		{ wire: "DebugREPLResult" },
		{ wire: "Alpha" },
	];
	const first = renderPermissionsToml(commands);
	const second = renderPermissionsToml([...commands].reverse());
	assert.equal(first, second);
	const parsed = parsePermissionsToml(first);
	assert.deepEqual(parsed.allow, ["Alpha", "DebugREPLResult", "Zeta"]);
	assert.deepEqual(parsed.identifiers, ["allow-mountain-commands"]);
	assert.deepEqual(parsed.aggregatePermissions, ["allow-mountain-commands"]);
});

test("capability permissions reject unknown and redundant grants", () => {
	const reference = [
		"## Default Permission",
		"",
		"#### This default permission set includes the following:",
		"",
		"- `allow-listen`",
		"- `allow-emit`",
		"",
		"## Permission Table",
		"",
		"`core:event:allow-listen`",
		"`core:event:allow-emit`",
		"`core:event:allow-emit-to`",
	].join("\n");
	const event = parsePermissionReference(reference, "core:event");
	const catalog = {
		namespaces: new Map([["core:event", event]]),
		app: new Set(["default", "allow-mountain-commands"]),
	};
	const result = validateCapabilityPermissions(
		["core:event:default", "core:event:allow-listen", "core:event:allow-nope", "missing"],
		catalog,
	);
	assert.deepEqual(result.redundant, [
		{ permission: "core:event:allow-listen", aggregate: "core:event:default" },
	]);
	assert.deepEqual(result.errors, [
		'unknown permission "core:event:allow-nope"',
		'unknown app permission "missing"',
	]);
});

test("scanWebviewSource derives event, literal plugin and drag permissions", () => {
	const permissions = new Set();
	const add = (permission) => permissions.add(permission);
	scanWebviewSource(
		[
			'import { listen } from "@tauri-apps/api/event";',
			'const call = "plugin:event|emit";',
			'const drag = "data-tauri-drag-region";',
			'import { invoke } from "@tauri-apps/api/core";',
		].join("\n"),
		"Fixture.ts",
		add,
	);
	assert.deepEqual([...permissions].sort(), [
		"core:event:allow-emit",
		"core:event:allow-listen",
		"core:event:allow-unlisten",
		"core:window:allow-internal-toggle-maximize",
		"core:window:allow-start-dragging",
	]);
	assert.throws(
		() => scanWebviewSource('import "@tauri-apps/api/window";', "Fixture.ts", add),
		/unclassified Tauri API import/,
	);
});

test("buildCapability merges required and app permissions in sorted order", () => {
	const capability = buildCapability(
		"default",
		{
			schema: "../gen/schemas/desktop-schema.json",
			windows: ["*"],
			remote: { urls: ["http://localhost:*"] },
			appPermissions: ["default"],
		},
		["core:window:allow-start-dragging", "core:event:allow-listen"],
	);
	assert.deepEqual(capability.permissions, [
		"core:event:allow-listen",
		"core:window:allow-start-dragging",
		"default",
	]);
});

test("renderTauriSecurityRust emits typed consts with escaped strings", () => {
	const rust = renderTauriSecurityRust({
		capability: {
			identifier: "default",
			permissions: ["core:event:allow-listen", "default"],
		},
		allowedCommands: ["Alpha", "Beta"],
		csp: {
			"default-src": "'self' land:",
			"script-src": "'self' 'unsafe-inline'",
		},
	});
	assert.match(rust, /pub const CAPABILITY_IDENTIFIER: &str = "default";/);
	assert.match(rust, /"core:event:allow-listen",\n\t"default",/);
	assert.match(rust, /"Alpha",\n\t"Beta",/);
	assert.ok(rust.includes('\t("script-src", "\'self\' \'unsafe-inline\'"),'));
});

test("validateCsp rejects unknown directives and malformed sources", () => {
	const valid = validateCsp(
		{
			"block-all-mixed-content": "",
			"default-src": "'self' land:",
			"connect-src": "'self' ipc: http://ipc.localhost https://tauri.localhost ws://127.0.0.1:* https:",
			"trusted-types": "dompurify WorkerApplication",
		},
		"fixture",
	);
	assert.deepEqual(valid.errors, []);
	assert.ok(valid.warnings.some((warning) => warning.includes("https:")));
	const invalid = validateCsp(
		{
			"script-src": "'self' not a valid source!",
			"made-up-src": "'self'",
		},
		"fixture",
	);
	assert.equal(invalid.errors.length, 3);
});

test("validateMimeRows requires unique sorted canonical rows", () => {
	const valid = [
		{ extension: "css", mediaType: "text/css; charset=utf-8" },
		{ extension: "js", mediaType: "application/javascript; charset=utf-8" },
		{ extension: "woff2", mediaType: "font/woff2" },
	];
	assert.deepEqual(validateMimeRows(valid), []);
	assert.equal(validateMimeRows([valid[1], valid[0]]).length, 1);
	assert.equal(
		validateMimeRows([
			{ extension: "css", mediaType: "text/css" },
			{ extension: "css", mediaType: "not a mime type" },
		]).length,
		2,
	);
});

test("parseMimeRows reads the Hosted::MIME ROWS declaration", () => {
	const rows = parseMimeRows(
		'pub const ROWS:&[(&str, &str)] = &[\n\t("css", "text/css; charset=utf-8"),\n\t("js", "application/javascript; charset=utf-8"),\n];',
	);
	assert.deepEqual(rows, [
		{ extension: "css", mediaType: "text/css; charset=utf-8" },
		{ extension: "js", mediaType: "application/javascript; charset=utf-8" },
	]);
});

test("the repository Tauri security surface is fresh and valid", () => {
	const { errors } = validateRepository(REPO_ROOT);
	assert.deepEqual(errors, []);
});
