#!/usr/bin/env node
/**
 * Deterministic, dependency-free checks for the vendored Tauri/Tao/Wry/plugin
 * patch boundary and the helper modules Land extracted from those patches.
 *
 * Run from anywhere: `node Script/VerifyTauriPatchBoundary.mjs`
 *
 * Checks:
 * - every file that differs from a fork's pristine `Current` branch is listed in
 *   `Script/Data/TauriPatchBoundary.json` (`patched` or `pending`), so a new
 *   ad-hoc upstream patch cannot land without being registered;
 * - Land markers (`Land patch boundary`, `// Land:`, `__LAND_*`) appear only in
 *   registered patch files, so the fork surface cannot spread silently;
 * - the extracted helper modules exist, are declared, and are the only place the
 *   policy lives (preflight headers, best-effort stderr, Wry Windows policy,
 *   log BestEffortWriter, localhost worker pool);
 * - the compile-time/DCE gates are intact (runtime-wry's automation env read is
 *   gtk-target-gated and cached; Wry Windows policy stays inside `webview2`);
 * - Mountain's Tauri ACL agrees with its `generate_handler!` block: every
 *   registered command is allowed in `permissions/default.toml` (honouring
 *   `#[tauri::command(rename = "...")]`) and no stale allow entry remains;
 * - every registered Tauri plugin that exposes commands has a matching
 *   capability permission prefix in `capabilities/default.json`.
 *
 * Writes nothing and needs no cargo/WebView. Exit code 1 on any failure.
 */
import { execFileSync } from "node:child_process";
import { existsSync, readFileSync, readdirSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const RepoRoot = join(dirname(fileURLToPath(import.meta.url)), "..");
const Registry = JSON.parse(
	readFileSync(join(RepoRoot, "Script/Data/TauriPatchBoundary.json"), "utf8"),
);
const TauriCrates = "Dependency/Tauri/Dependency/Tauri/crates";
const WrySrc = "Dependency/Tauri/Dependency/Wry/src";
const PluginsSrc =
	"Dependency/Tauri/Dependency/PluginsWorkspace/plugins";
const Mountain = "Element/Mountain";

const Passed = [];
const Failed = [];
const Warnings = [];
const Check = (Name, Condition, Detail = "") => {
	if (Condition) Passed.push(Name);
	else Failed.push(`${Name}${Detail ? ` :: ${Detail}` : ""}`);
};
const Warn = (Message) => Warnings.push(Message);
const Read = (Relative) => readFileSync(join(RepoRoot, Relative), "utf8");
const Exists = (Relative) => existsSync(join(RepoRoot, Relative));
const Count = (Text, Needle) => Text.split(Needle).length - 1;

const Git = (Fork, Args) => {
	try {
		return execFileSync("git", ["-C", join(RepoRoot, Fork), ...Args], {
			encoding: "utf8",
			stdio: ["ignore", "pipe", "ignore"],
		});
	} catch {
		return null;
	}
};

// ---- 1. Patch-boundary registry ------------------------------------------

const GitAvailable = Git(".", ["--version"]) !== null;
if (!GitAvailable) Warn("git is not available; skipped the diff-based boundary checks.");

for (const [Fork, Spec] of Object.entries(Registry.forks)) {
	const Patched = new Set(Spec.patched);
	const Pending = new Set(Object.values(Spec.pending || {}).flat());
	if (!GitAvailable) continue;

	const Diff = Git(Fork, ["diff", "--name-only", Spec.upstreamBranch]);
	if (Diff === null) {
		Warn(
			`${Fork}: upstream branch '${Spec.upstreamBranch}' is not present; skipped boundary diff.`,
		);
		continue;
	}

	const Status =
		Git(Fork, ["status", "--porcelain", "--untracked-files=all"]) ?? "";
	const Untracked = Status.split(/\r?\n/)
		.filter((Line) => Line.startsWith("?? "))
		.map((Line) => Line.slice(3).trim())
		.filter(Boolean);
	const Tracked = Diff.split(/\r?\n/)
		.map((Line) => Line.trim())
		.filter(Boolean);
	const Actual = new Set([...Tracked, ...Untracked]);

	const Unregistered = [...Actual].filter(
		(File) => !Patched.has(File) && !Pending.has(File),
	);
	const Stale = [...Patched].filter((File) => !Actual.has(File));
	const PendingTouched = [...Actual].filter(
		(File) => Pending.has(File) && !Patched.has(File),
	);

	Check(
		`${Fork}: every modified upstream file is registered`,
		Unregistered.length === 0,
		Unregistered.join(", "),
	);
	Check(
		`${Fork}: every registry entry still differs from upstream`,
		Stale.length === 0,
		Stale.join(", "),
	);
	if (PendingTouched.length > 0) {
		Warn(
			`${Fork}: pending patch files are now present; fold them into 'patched' in Script/Data/TauriPatchBoundary.json: ${PendingTouched.join(", ")}`,
		);
	}

	// Land markers may only appear inside registered patch files.
	const Grep = Git(Fork, [
		"grep",
		"-l",
		"-E",
		Registry.markerPattern,
		"--",
		"*.rs",
		"*.js",
		"*.ts",
	]);
	if (Grep !== null) {
		const Marked = Grep.split(/\r?\n/)
			.map((Line) => Line.trim())
			.filter(Boolean);
		const UnregisteredMarkers = Marked.filter((File) => !Actual.has(File));
		Check(
			`${Fork}: Land markers stay inside registered patch files`,
			UnregisteredMarkers.length === 0,
			UnregisteredMarkers.join(", "),
		);
	}
}

// ---- 2. Extracted helper modules are declared and wired ------------------

// Tauri: CORS preflight cache policy.
{
	const Protocol = Read(`${TauriCrates}/tauri/src/ipc/protocol.rs`);
	Check(
		"tauri: protocol.rs declares the extracted preflight module",
		Protocol.includes("mod preflight;"),
	);
	Check(
		"tauri: protocol.rs calls preflight::cache_headers",
		Protocol.includes("preflight::cache_headers("),
	);
	Check(
		"tauri: protocol.rs no longer hard-codes the preflight max-age",
		!Protocol.includes("ACCESS_CONTROL_MAX_AGE"),
	);
	Check(
		"tauri: preflight helper exists with tests",
		Exists(`${TauriCrates}/tauri/src/ipc/protocol/preflight.rs`) &&
			Read(`${TauriCrates}/tauri/src/ipc/protocol/preflight.rs`).includes(
				"pub(crate) fn cache_headers(",
			),
	);
}

// Tauri + tauri-runtime-wry: best-effort diagnostics.
{
	Check(
		"tauri-utils: diagnostics module declared",
		Read(`${TauriCrates}/tauri-utils/src/lib.rs`).includes(
			"pub mod diagnostics;",
		),
	);
	Check(
		"tauri-utils: best_effort_stderr defined",
		Exists(`${TauriCrates}/tauri-utils/src/diagnostics.rs`) &&
			Read(`${TauriCrates}/tauri-utils/src/diagnostics.rs`).includes(
				"pub fn best_effort_stderr(",
			),
	);
	for (const [File, Expected] of [
		["tauri/src/app.rs", 3],
		["tauri/src/image/mod.rs", 1],
		["tauri/src/webview/mod.rs", 1],
		["tauri-runtime-wry/src/lib.rs", 2],
	]) {
		const Source = Read(`${TauriCrates}/${File}`);
		const Found = Count(
			Source,
			"tauri_utils::diagnostics::best_effort_stderr(",
		);
		Check(
			`${File}: uses the shared best-effort stderr helper (${Expected} sites)`,
			Found === Expected,
			`found ${Found}`,
		);
		Check(
			`${File}: no inline stderr write_fmt replacement remains`,
			!Source.includes("::std::io::Write::write_fmt("),
		);
	}
}

// tauri-runtime-wry: compile-time/DCE gate for the automation env read.
{
	const RuntimeWry = Read(`${TauriCrates}/tauri-runtime-wry/src/lib.rs`);
	Check(
		"runtime-wry: TAURI_WEBVIEW_AUTOMATION is read once on gtk targets only",
		Count(RuntimeWry, '"TAURI_WEBVIEW_AUTOMATION"') === 1 &&
			RuntimeWry.includes("std::sync::OnceLock<bool>") &&
			RuntimeWry.includes("let automation_enabled = false;"),
	);
}

// Wry: Windows application-surface policy + shared WebView2 environment.
{
	const Webview2 = Read(`${WrySrc}/webview2/mod.rs`);
	Check(
		"wry: webview2/mod.rs declares the policy module",
		Webview2.includes("mod policy;"),
	);
	Check(
		"wry: background throttling delegates to policy helper",
		Webview2.includes("policy::background_throttling_switches("),
	);
	Check(
		"wry: body chunk size comes from policy constant",
		Webview2.includes("policy::CUSTOM_PROTOCOL_BODY_CHUNK_SIZE"),
	);
	Check(
		"wry: policy helper exists with tests",
		Exists(`${WrySrc}/webview2/policy.rs`) &&
			Read(`${WrySrc}/webview2/policy.rs`).includes(
				"pub(crate) fn background_throttling_switches(",
			),
	);
	Check(
		"wry: util defines best_effort_stderr",
		Read(`${WrySrc}/util.rs`).includes(
			"pub(crate) fn best_effort_stderr(",
		),
	);
	Check(
		"wry: webview2 dispatch uses best_effort_stderr",
		Webview2.includes("crate::util::best_effort_stderr("),
	);
	Check(
		"wry: wkwebview download uses best_effort_stderr",
		Read(`${WrySrc}/wkwebview/download.rs`).includes(
			"crate::util::best_effort_stderr(",
		),
	);
	Check(
		"wry: password autosave stays disabled",
		Webview2.includes("SetIsPasswordAutosaveEnabled(false)"),
	);
	Check(
		"wry: shared WebView2 environment cache still wired",
		Webview2.includes("cached_environment()") &&
			Read(`${WrySrc}/web_context.rs`).includes(
				"pub(crate) fn cache_environment(",
			),
	);
}

// Plugins: log BestEffortWriter + localhost worker pool.
{
	const LogLib = Read(`${PluginsSrc}/log/src/lib.rs`);
	Check(
		"plugins/log: best_effort module declared",
		LogLib.includes("mod best_effort;"),
	);
	Check(
		"plugins/log: BestEffortWriter imported from the module",
		LogLib.includes("use self::best_effort::BestEffortWriter;"),
	);
	Check(
		"plugins/log: inline writer removed from lib.rs",
		!LogLib.includes("struct BestEffortWriter<W>(W);"),
	);
	Check(
		"plugins/log: best_effort.rs defines the writer",
		Exists(`${PluginsSrc}/log/src/best_effort.rs`) &&
			Read(`${PluginsSrc}/log/src/best_effort.rs`).includes(
				"pub(crate) struct BestEffortWriter<W>",
			),
	);
	Check(
		"plugins/log: every sink target is wrapped",
		Count(LogLib, "BestEffortWriter(") >= 4,
		`found ${Count(LogLib, "BestEffortWriter(")}`,
	);

	const LocalhostLib = Read(`${PluginsSrc}/localhost/src/lib.rs`);
	Check(
		"plugins/localhost: pool module declared",
		LocalhostLib.includes("mod pool;"),
	);
	Check(
		"plugins/localhost: accept loop delegates to pool::serve",
		LocalhostLib.includes("pool::serve("),
	);
	Check(
		"plugins/localhost: sequential upstream loop removed from lib.rs",
		!LocalhostLib.includes("for req in server.incoming_requests()"),
	);
	Check(
		"plugins/localhost: bind failure no longer expects/panics",
		!LocalhostLib.includes('expect("Unable to spawn server")'),
	);
	Check(
		"plugins/localhost: pool.rs defines serve + worker_count",
		Exists(`${PluginsSrc}/localhost/src/pool.rs`) &&
			Read(`${PluginsSrc}/localhost/src/pool.rs`).includes(
				"pub(crate) fn serve<",
			) &&
			Read(`${PluginsSrc}/localhost/src/pool.rs`).includes(
				"pub(crate) fn worker_count(",
			),
	);
}

// ---- 3. Mountain Tauri integration: plugins, ACL, commands ----------------

const BuildRs = Read(
	`${Mountain}/Configuration/Source/Binary/Main/Entry/Window/Build.rs`,
);
const Capability = JSON.parse(
	Read(`${Mountain}/capabilities/default.json`),
);
const CapabilityPermissions = new Set(Capability.permissions || []);

// Plugins registered by the app. `localhost` exposes no Tauri commands, so it
// has no capability prefix to grant.
const RegisteredPlugins = [
	["dialog", BuildRs.includes("tauri_plugin_dialog::init()")],
	["fs", BuildRs.includes("tauri_plugin_fs::init()")],
	["log", BuildRs.includes("LoggingPluginFn(")],
];
for (const [Plugin, Registered] of RegisteredPlugins) {
	if (!Registered) continue;
	const Granted = [...CapabilityPermissions].some((Permission) =>
		Permission.startsWith(`${Plugin}:`),
	);
	Check(
		`mountain: capability grants at least one ${Plugin}:* permission for the registered plugin`,
		Granted,
	);
}

// Command allow-list vs `generate_handler!`.
const HandlerMatch = BuildRs.match(
	/generate_handler!\[([\s\S]*?)^\t\t\]\)/m,
);
Check(
	"mountain: invoke_handler block found",
	HandlerMatch !== null,
);
if (HandlerMatch) {
	const Lines = HandlerMatch[1].split(/\r?\n/);
	const Handlers = [];
	let Gated = false;
	for (const Line of Lines) {
		const Trimmed = Line.trim();
		if (Trimmed.startsWith("#[cfg(")) {
			Gated = true;
			continue;
		}
		const Name = Trimmed.match(
			/^(?:crate|super)::[A-Za-z0-9_:]+::([A-Za-z0-9_]+)\s*,?\s*$/,
		);
		if (Name) {
			Handlers.push({ Name: Name[1], Gated });
			Gated = false;
		}
	}

	// `#[tauri::command(rename = "WireName")]` in the Window module directory.
	const WindowDir = join(
		RepoRoot,
		Mountain,
		"Configuration/Source/Binary/Main/Entry/Window",
	);
	const Renames = new Map();
	for (const Entry of readdirSync(WindowDir)) {
		if (!Entry.endsWith(".rs")) continue;
		const Source = readFileSync(join(WindowDir, Entry), "utf8");
		const RenamePattern =
			/#\[tauri::command\(rename = "([^"]+)"\)\]\s*(?:pub(?:\([^)]*\))?\s+)?(?:async\s+)?fn\s+([A-Za-z0-9_]+)/g;
		for (const Match of Source.matchAll(RenamePattern)) {
			Renames.set(Match[2], Match[1]);
		}
	}

	const Toml = Read(`${Mountain}/permissions/default.toml`);
	const AllowMatch = Toml.match(/commands\.allow\s*=\s*\[([\s\S]*?)\]/);
	const Allowed = new Set(
		AllowMatch
			? [...AllowMatch[1].matchAll(/"([^"]+)"/g)].map((M) => M[1])
			: [],
	);
	const WireName = (Handler) => Renames.get(Handler) || Handler;

	const Unallowed = Handlers.filter(
		(Handler) => !Handler.Gated && !Allowed.has(WireName(Handler.Name)),
	);
	Check(
		"mountain: every registered command is allowed by permissions/default.toml",
		Handlers.length > 0 && Unallowed.length === 0,
		Unallowed.map((Handler) => WireName(Handler.Name)).join(", "),
	);

	const KnownWireNames = new Set(Handlers.map((Handler) => WireName(Handler.Name)));
	const StaleAllow = [...Allowed].filter((Name) => !KnownWireNames.has(Name));
	Check(
		"mountain: no stale command allow-list entry",
		StaleAllow.length === 0,
		StaleAllow.join(", "),
	);
}

// ---- 4. Mountain artifact reuse: diagnostic keys are not baked ------------

// `Profile`, `Pack`, `Bundle` and `Compiler` only feed the debug startup
// banner. Baking them as `cargo:rustc-env` split Mountain's compile fingerprint
// between variants that differ only in `Pack` (debug-bundled vs
// debug-bundled-all), so they must stay runtime reads.
{
	const BuildScript = Read(`${Mountain}/Configuration/Build.rs`);
	const Banner = Read(
		`${Mountain}/Configuration/Source/Binary/Main/Entry/Parse/Run.rs`,
	);
	for (const Key of ["Profile", "Pack", "Bundle", "Compiler"]) {
		Check(
			`mountain: ${Key} is not baked as a compile-time input`,
			!BuildScript.includes(`"${Key}"`),
		);
		Check(
			`mountain: startup banner reads ${Key} at runtime, not via option_env!`,
			!Banner.includes(`option_env!("${Key}")`) &&
				Banner.includes(`std::env::var("${Key}")`),
		);
	}
}

for (const Name of Passed) console.log(`PASS ${Name}`);
for (const Name of Warnings) console.log(`WARN ${Name}`);
for (const Name of Failed) console.log(`FAIL ${Name}`);
console.log(`\n${Passed.length} passed, ${Failed.length} failed, ${Warnings.length} warnings`);
if (Failed.length > 0) process.exitCode = 1;
