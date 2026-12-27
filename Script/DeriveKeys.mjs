#!/usr/bin/env node
/**
 * Generate Mountain's fact-derived key tables from the parsed VS Code facts
 * and the authored Rust route source.
 *
 *   node Script/DeriveKeys.mjs           # write changed artifacts
 *   node Script/DeriveKeys.mjs --check   # exit 1 when stale, write nothing
 *
 * Writes only:
 * - Element/Mountain/Configuration/Generated/Fact/Keys.rs
 * - Element/Mountain/Configuration/Generated/Fact/Keys.certificate.json
 *
 * Writes are atomic per file and skipped when the rendered text is unchanged.
 * Consumers (`SCM_METHODS.rs`, `LanguageFeatures/Routing/Channels.rs`) only
 * re-export the generated constants; they hold no key literals.
 */
import {
	existsSync,
	mkdirSync,
	readFileSync,
	renameSync,
	writeFileSync,
} from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { Derive } from "./Derive/FactKeys.mjs";

const REPO_ROOT = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const CheckOnly = process.argv.includes("--check");

const { artifacts, counts } = Derive(REPO_ROOT);

let changed = 0;
for (const [RelativePath, Text] of artifacts) {
	const AbsolutePath = join(REPO_ROOT, RelativePath);
	const Current = existsSync(AbsolutePath)
		? readFileSync(AbsolutePath, "utf8")
		: null;
	if (Current === Text) {
		console.log(`unchanged ${RelativePath}`);
		continue;
	}
	changed += 1;
	if (CheckOnly) {
		console.error(`stale ${RelativePath}`);
		continue;
	}
	mkdirSync(dirname(AbsolutePath), { recursive: true });
	const TemporaryPath = `${AbsolutePath}.tmp-${process.pid}`;
	writeFileSync(TemporaryPath, Text, "utf8");
	renameSync(TemporaryPath, AbsolutePath);
	console.log(`wrote ${RelativePath}`);
}

console.log(
	`derived keys: ScmMethods=${counts.ScmMethods}, LanguageFeatureChannels=${counts.LanguageFeatureChannels}`,
);

if (CheckOnly && changed > 0) {
	console.error(
		`stale: ${changed} generated key artifact(s) differ; run \`node Script/DeriveKeys.mjs\``,
	);
	process.exit(1);
}
