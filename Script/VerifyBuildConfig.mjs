#!/usr/bin/env node
/**
 * Deterministic, dependency-free checks for Land's build configuration.
 *
 * Run from anywhere: `node Script/VerifyBuildConfig.mjs`
 *
 * Checks the invariants that are easy to break silently and expensive to
 * discover in a 96-profile rebuild:
 *
 * - `.cargo/config.toml` owns no `[profile.release]` table: Cargo lets config
 *   profile keys override the manifest, so a second `lto = true` there silently
 *   re-enabled the fat-LTO path the manifest documents as ICE-disabled.
 * - `.cargo/config.toml` leaves `[build] jobs` unset so Cargo uses every
 *   logical CPU instead of a hardcoded count.
 * - the workspace manifest keeps the documented release profile
 *   (`lto = false`, `codegen-units = 1`, `panic = "abort"`, `strip = true`).
 * - Maintain's Tauri `--config` override blanks `build.beforeBuildCommand`
 *   (the Sky turbo build already ran once in Maintain's Execute stage; the
 *   tracked `tauri.conf.json` hook would run it a second time per profile).
 * - Maintain still runs the Sky `prepublishOnly --filter=@codeeditorland/sky
 *   --force` build before it starts the Tauri CLI, so blanking the hook cannot
 *   drop the only frontend build.
 *
 * Writes nothing and needs no cargo/Node build. Exit code 1 on any failure.
 */
import { readFileSync, existsSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const RepoRoot = join(dirname(fileURLToPath(import.meta.url)), "..");
const CargoConfigPath = join(RepoRoot, ".cargo/config.toml");
const ManifestPath = join(RepoRoot, "Cargo.toml");
const TauriConfigPath = join(RepoRoot, "Element/Mountain/tauri.conf.json");
const OverridePath = join(
	RepoRoot,
	"Element/Maintain/Configuration/Source/Build/Driver/CLI/Stage/TauriConfigOverride.rs",
);
const ExecutePath = join(
	RepoRoot,
	"Element/Maintain/Configuration/Source/Build/Driver/CLI/Stage/Execute.rs",
);

const Passed = [];
const Failed = [];
const Check = (Name, Condition, Detail = "") => {
	if (Condition) Passed.push(Name);
	else Failed.push(`${Name}${Detail ? ` :: ${Detail}` : ""}`);
};

const Read = (Path) => readFileSync(Path, "utf8").replace(/\r\n/g, "\n");

/** Return the body of a top-level TOML table (or `""` when absent). */
const Table = (Text, Name) => {
	const Lines = Text.split("\n");
	const Start = Lines.findIndex((Line) => Line.trim() === `[${Name}]`);
	if (Start < 0) return "";
	const Out = [];
	for (let Index = Start + 1; Index < Lines.length; Index += 1) {
		if (/^\s*\[/.test(Lines[Index])) break;
		Out.push(Lines[Index]);
	}
	return Out.join("\n");
};

/** Strip `#` comments from a TOML snippet without touching quoted strings. */
const Uncommented = (Text) =>
	Text
		.split("\n")
		.map((Line) => {
			let InString = false;
			for (let Index = 0; Index < Line.length; Index += 1) {
				const Char = Line[Index];
				if (Char === '"' && Line[Index - 1] !== "\\") InString = !InString;
				else if (Char === "#" && !InString) return Line.slice(0, Index);
			}
			return Line;
		})
		.join("\n");

const CargoConfig = Read(CargoConfigPath);
const CargoConfigCode = Uncommented(CargoConfig);
const Manifest = Read(ManifestPath);
const ManifestCode = Uncommented(Manifest);

// ---- 1. Cargo config owns no release profile -------------------------------

Check(
	".cargo/config.toml defines no [profile.release] table",
	!/^\s*\[profile\.release\]\s*$/m.test(CargoConfigCode),
	"config profile keys override Cargo.toml; keep [profile.release] in the manifest only",
);

Check(
	".cargo/config.toml defines no lto setting",
	!/^\s*lto\s*=/m.test(CargoConfigCode),
	"lto must be decided in the manifest's [profile.release]",
);

const BuildTable = Uncommented(Table(CargoConfig, "build"));
Check(
	".cargo/config.toml leaves [build] jobs unset (Cargo auto-detects logical CPUs)",
	!/^\s*jobs\s*=/m.test(BuildTable),
	"hardcoding jobs under-uses hosts with more cores",
);

Check(
	".cargo/config.toml keeps target-dir = \"Target\"",
	/^\s*target-dir\s*=\s*"Target"\s*$/m.test(BuildTable),
);

Check(
	".cargo/config.toml keeps dev dependencies non-incremental",
	/^\s*incremental\s*=\s*false\s*$/m.test(
		Table(CargoConfig, 'profile.dev.package."*"'),
	),
	"per-crate incremental state for third-party dependencies is the disk blow-up",
);

// ---- 2. Manifest keeps the documented release profile ----------------------

const ReleaseTable = Uncommented(Table(Manifest, "profile.release"));
Check(
	"Cargo.toml [profile.release] keeps lto = false (rustc thin_lto ICE workaround)",
	/^\s*lto\s*=\s*false\s*$/m.test(ReleaseTable),
	"re-enable only with a toolchain that passes the release link and update this check",
);
Check(
	"Cargo.toml [profile.release] keeps codegen-units = 1",
	/^\s*codegen-units\s*=\s*1\s*$/m.test(ReleaseTable),
);
Check(
	"Cargo.toml [profile.release] keeps panic = \"abort\"",
	/^\s*panic\s*=\s*"abort"\s*$/m.test(ReleaseTable),
);
Check(
	"Cargo.toml [profile.release] keeps strip = true",
	/^\s*strip\s*=\s*true\s*$/m.test(ReleaseTable),
);

// ---- 3. Tauri beforeBuildCommand is not run twice --------------------------

Check("Maintain TauriConfigOverride.rs exists", existsSync(OverridePath));
Check("Maintain Execute.rs exists", existsSync(ExecutePath));
Check("Mountain tauri.conf.json exists", existsSync(TauriConfigPath));

const Override = existsSync(OverridePath) ? Read(OverridePath) : "";
const Execute = existsSync(ExecutePath) ? Read(ExecutePath) : "";
const TauriConfig = existsSync(TauriConfigPath)
	? JSON.parse(Read(TauriConfigPath))
	: {};

Check(
	"Maintain's Tauri override blanks build.beforeBuildCommand",
	/Blank_Before_Build\s*\(\s*&mut\s+Config\s*\)/.test(Override) &&
		/Config\["build"\]\["beforeBuildCommand"\]\s*=\s*serde_json::json!\(""\)/.test(
			Override,
		),
	"tauri-cli skips an empty HookCommand; without it the Sky turbo build runs twice per Tauri profile",
);

Check(
	"Maintain's Execute stage still builds Sky pages before the Tauri CLI",
	/"run"[\s\S]{0,80}"prepublishOnly"[\s\S]{0,120}"--filter=@codeeditorland\/sky"/.test(
		Execute,
	) && /Frontend::Run::Fn/.test(Execute),
	"blanking beforeBuildCommand is only safe while Maintain owns the one Sky build",
);

Check(
	"tauri.conf.json still declares the tracked beforeBuildCommand Maintain overrides",
	typeof TauriConfig?.build?.beforeBuildCommand === "string" &&
		TauriConfig.build.beforeBuildCommand.trim().length > 0,
	"if the tracked hook is removed, delete the override and this check together",
);

// ---- Report ----------------------------------------------------------------

for (const Name of Passed) console.log(`PASS ${Name}`);
for (const Detail of Failed) console.error(`FAIL ${Detail}`);

console.log(`\n${Passed.length} passed, ${Failed.length} failed`);
process.exit(Failed.length === 0 ? 0 : 1);
