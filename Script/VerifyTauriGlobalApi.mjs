#!/usr/bin/env node
/**
 * Deterministic, dependency-free checks for the lazy Tauri global API policy.
 *
 * Run from anywhere: `node Script/VerifyTauriGlobalApi.mjs`
 *
 * Checks:
 * - the matrix-used Mountain base config disables `app.withGlobalTauri`, and
 *   the unused production config is aligned so it cannot reintroduce the
 *   eager bundle by accident;
 * - `TauriConfigOverride` does not emit `withGlobalTauri` (it cannot re-enable
 *   the global API for any matrix variant);
 * - the Store host template binds every Tauri port through the
 *   `globalThis.__LAND_HOST__?.<Port>` seam and names no `__TAURI__` global;
 * - every authored runtime TS/JS file that mentions `__TAURI__` is either a
 *   debug-only diagnostic or also carries an `__TAURI_INTERNALS__` /
 *   `@tauri-apps/api` fallback;
 * - prints the eager payload (core global bundle plus registered plugin global
 *   API scripts) that is no longer injected per main-frame document.
 *
 * Writes nothing and needs no cargo/WebView. Exit code 1 on any failure.
 */
import { existsSync, readFileSync, readdirSync, statSync } from "node:fs";
import { dirname, join, relative, sep } from "node:path";
import { fileURLToPath } from "node:url";

const RepoRoot = join(dirname(fileURLToPath(import.meta.url)), "..");
const TauriRoot = join(RepoRoot, "Dependency/Tauri/Dependency/Tauri");
const PluginsRoot = join(RepoRoot, "Dependency/Tauri/Dependency/PluginsWorkspace/plugins");
const MountainRoot = join(RepoRoot, "Element/Mountain");
const StoreTemplate = join(
	RepoRoot,
	"Substrate/Store/Source/Interface/Host/Declaration/Template/Defaults_Decl.rs",
);
const TauriConfigOverride = join(
	RepoRoot,
	"Element/Maintain/Configuration/Source/Build/Driver/CLI/Stage/TauriConfigOverride.rs",
);

const Passed = [];
const Failed = [];
const Check = (Name, Condition, Detail = "") => {
	if (Condition) Passed.push(Name);
	else Failed.push(`${Name}${Detail ? ` :: ${Detail}` : ""}`);
};

const ReadJson = (Path) => JSON.parse(readFileSync(Path, "utf8"));

// ---- 1. Config flags -------------------------------------------------------

for (const Name of ["tauri.conf.json", "tauri.conf.prod.json"]) {
	const Path = join(MountainRoot, Name);
	const Config = ReadJson(Path);
	Check(
		`${Name}: app.withGlobalTauri is false`,
		Config.app?.withGlobalTauri === false,
		`got ${JSON.stringify(Config.app?.withGlobalTauri)}`,
	);
}

const OverrideSource = readFileSync(TauriConfigOverride, "utf8");
Check(
	"TauriConfigOverride does not emit withGlobalTauri",
	!OverrideSource.includes("withGlobalTauri") &&
		!OverrideSource.includes("with_global_tauri"),
);

// ---- 2. Store host template bindings --------------------------------------

const TemplateSource = readFileSync(StoreTemplate, "utf8");
Check(
	"Store host template names no __TAURI__ global",
	!TemplateSource.includes("__TAURI__"),
);
Check(
	"Store host template names no globalThis.__TAURI",
	!TemplateSource.includes("globalThis.__TAURI"),
);
const Ports = [
	"Invoke",
	"OpenWindow",
	"ReadFile",
	"WriteFile",
	"ShowDialog",
	"Clipboard",
	"Emit",
	"Listen",
	"Path",
	"Env",
	"Exit",
];
for (const Port of Ports) {
	Check(
		`Store host template binds ${Port} to __LAND_HOST__`,
		TemplateSource.includes(
			`String::from("${Port}=globalThis.__LAND_HOST__?.${Port}")`,
		),
	);
}

// ---- 3. Authored runtime fallbacks ---------------------------------------

const SourceRoots = [
	"Element/Sky/Source",
	"Element/Wind/Source",
	"Element/Rest/Configuration/Source",
	"Element/Cocoon/Source",
	"Element/Common/Source",
	"Element/Worker/Source",
	"Element/Mountain/Configuration/Source",
	"Element/Maintain/Configuration/Source",
].map((Root) => join(RepoRoot, Root));

const SkippedDirs = new Set([
	"node_modules",
	"Target",
	"target",
	".git",
	"Documentation",
	"Generated",
	"dist",
	"out",
]);
const Extensions = [".ts", ".tsx", ".js", ".jsx", ".mjs", ".cjs", ".astro"];

const Walk = (Directory, Found = []) => {
	if (!existsSync(Directory)) return Found;
	for (const Entry of readdirSync(Directory)) {
		const Full = join(Directory, Entry);
		const Stats = statSync(Full);
		if (Stats.isDirectory()) {
			if (SkippedDirs.has(Entry)) continue;
			Walk(Full, Found);
		} else if (
			!Entry.endsWith(".d.ts") &&
			Extensions.some((Ext) => Entry.endsWith(Ext))
		) {
			Found.push(Full);
		}
	}
	return Found;
};

const DiagnosticOnly = new Set([
	join(
		RepoRoot,
		"Element/Mountain/Configuration/Source/Binary/Build/Builder/WindowBuild/TauriDiag.ts",
	),
]);

const Mentions = [];
for (const Root of SourceRoots) {
	for (const File of Walk(Root)) {
		const Text = readFileSync(File, "utf8");
		if (!Text.includes("__TAURI__")) continue;
		Mentions.push(relative(RepoRoot, File).split(sep).join("/"));
		if (DiagnosticOnly.has(File)) continue;
		const HasFallback =
			Text.includes("__TAURI_INTERNALS__") ||
			Text.includes("@tauri-apps/api");
		Check(
			`fallback present: ${relative(RepoRoot, File).split(sep).join("/")}`,
			HasFallback,
			"references __TAURI__ without __TAURI_INTERNALS__ or @tauri-apps/api",
		);
	}
}
Check(
	"authored sources still inspected",
	Mentions.length > 0,
	"no __TAURI__ references found; walker may be misconfigured",
);

// ---- 4. Expected eager payload savings -----------------------------------

const RegisteredPlugins = ["dialog", "fs", "log"];
const Bundle = join(TauriRoot, "crates/tauri/scripts/bundle.global.js");
const Files = [Bundle, ...RegisteredPlugins.map((Name) => join(PluginsRoot, Name, "api-iife.js"))];
let Total = 0;
for (const File of Files) {
	if (!existsSync(File)) {
		Check(`payload asset exists: ${relative(RepoRoot, File)}`, false);
		continue;
	}
	const Bytes = statSync(File).size;
	Total += Bytes;
	console.log(`EAGER ${Bytes.toString().padStart(6)} B  ${relative(RepoRoot, File).split(sep).join("/")}`);
}
console.log(`EAGER ${Total.toString().padStart(6)} B  total no longer injected per main-frame document`);

for (const Name of Passed) console.log(`PASS ${Name}`);
for (const Name of Failed) console.log(`FAIL ${Name}`);
console.log(`\n${Passed.length} passed, ${Failed.length} failed`);
if (Failed.length > 0) process.exitCode = 1;
