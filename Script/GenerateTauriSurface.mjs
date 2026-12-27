#!/usr/bin/env node
/**
 * Generate Mountain's Tauri ACL artifacts from the handler registrations and
 * the shared security descriptor.
 *
 *   node Script/GenerateTauriSurface.mjs           # write changed artifacts
 *   node Script/GenerateTauriSurface.mjs --check   # exit 1 when stale
 *
 * Writes only:
 * - Element/Mountain/permissions/default.toml
 * - Element/Mountain/capabilities/<name>.json (one per descriptor capability)
 * - Element/Mountain/Configuration/Generated/Tauri/Security.rs (typed table)
 *
 * Writes are atomic per file and skipped when the rendered text is unchanged.
 */
import { existsSync, mkdirSync, readFileSync, renameSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { REPO_ROOT, renderArtifacts } from "./TauriSurface.mjs";

const CheckOnly = process.argv.includes("--check");
const { artifacts, commands, required } = renderArtifacts(REPO_ROOT);

let changed = 0;
for (const [relativePath, text] of artifacts) {
	const absolutePath = join(REPO_ROOT, relativePath);
	const current = existsSync(absolutePath)
		? readFileSync(absolutePath, "utf8")
		: null;
	if (current === text) {
		console.log(`unchanged ${relativePath}`);
		continue;
	}
	changed += 1;
	if (CheckOnly) {
		console.error(`stale ${relativePath}`);
		continue;
	}
	mkdirSync(dirname(absolutePath), { recursive: true });
	const temporaryPath = `${absolutePath}.tmp-${process.pid}`;
	writeFileSync(temporaryPath, text, "utf8");
	renameSync(temporaryPath, absolutePath);
	console.log(`wrote ${relativePath}`);
}

console.log(
	`registered commands: ${commands.length}; required webview permissions: ${[...required.keys()].sort().join(", ")}`,
);

if (CheckOnly && changed > 0) {
	console.error(
		`${changed} artifact(s) stale; run \`node Script/GenerateTauriSurface.mjs\``,
	);
	process.exitCode = 1;
}
