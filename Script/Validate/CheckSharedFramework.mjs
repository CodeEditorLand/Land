#!/usr/bin/env node
/**
 * # Script/Validate/CheckSharedFramework: cross-repository regression checks
 *
 * Hard rules (always fail):
 * - `.fcd` is not reintroduced anywhere in authored trees;
 * - the `PartZIndex` payload rewrite stays disabled in `Payload_Table.rs`, and
 *   built Sky/Rest assets never contain `data-land-part-zindex`;
 * - generated artifacts under `.config/land/generated` carry no TODO/FIXME/
 *   PLACEHOLDER/todo!/unimplemented! markers;
 * - every authored JSON manifest (package/tsconfig/turbo/tauri/DTO/gen schema)
 *   parses as strict JSON;
 * - no Substrate crate depends on an Element crate (layering).
 *
 * Ratchet rules (fail when the count rises above the checked-in baseline):
 * - `lock_unwrap`: `.lock()/.read()/.write()` followed by `.unwrap()/.expect()`
 *   in production Rust outside tests;
 * - `ignored_io_write`: `let _ = std::fs::{write,rename,create_dir_all,copy}`
 *   in production Rust outside tests;
 * - `empty_object_fallback`: `unwrap_or_else(|_| "{}")`;
 * - `reqwest_client_new`: `reqwest::Client::new()` (no timeout configured);
 * - `chars_next_unwrap`: `.chars().next().unwrap()`;
 * - `to_string_pretty_fallback`: pretty JSON serialization falling back to `{}`.
 *
 * The defensive-coding-framework agent owns the shared helpers
 * (`Hosted::Poison::Recover::Fn`, `Hosted::File::WriteAtomic::Fn`,
 * `Hosted::Text::Next_Char::Fn`); these ratchets keep their debt moving down.
 *
 * Baseline update (only after reviewing the reduction):
 *   node Script/Validate/CheckSharedFramework.mjs --UpdateBaseline
 *
 *   node Script/Validate/CheckSharedFramework.mjs [--Strict] [--Json] [--UpdateBaseline]
 */
import { readdirSync } from "node:fs";
import { join } from "node:path";
import { pathToFileURL } from "node:url";
import { CreateReport, Main } from "./lib/Harness.mjs";
import {
	IsDirectory,
	IsFile,
	ReadJson,
	ReadText,
	RelativeTo,
	RepoRoot,
	Sample,
	WalkFiles,
	WriteJson,
} from "./lib/Repository.mjs";
import { ParseToml } from "./lib/Toml.mjs";

export const Name = "shared-framework";

/** Relative path of the ratchet baseline. */
export const BaselineRelative =
	"Script/Validate/Baseline/shared-framework.json";

/** Production anti-pattern ratchets (single-line regexes). */
export const RatchetRules = [
	{
		Id: "lock_unwrap",
		Pattern: /\.(lock|read|write)\(\)\s*\.(unwrap|expect)\(/,
		Why: "use Hosted::Poison::Recover::Fn with unwrap_or_else",
	},
	{
		Id: "ignored_io_write",
		Pattern: /let _ = (std::)?fs::(write|rename|create_dir_all|copy)/,
		Why: "propagate or log required IO; use Hosted::File::WriteAtomic::Fn",
	},
	{
		Id: "empty_object_fallback",
		Pattern: /unwrap_or_else\(\|_\| "\{\}"/,
		Why: "do not replace a serialization failure with {} before persistence",
	},
	{
		Id: "reqwest_client_new",
		Pattern: /reqwest::Client::new\(\)/,
		Why: "build the client with an explicit timeout",
	},
	{
		Id: "chars_next_unwrap",
		Pattern: /\.chars\(\)\.next\(\)\.unwrap\(\)/,
		Why: "use Hosted::Text::Next_Char::Fn for a checked UTF-8 advance",
	},
	{
		Id: "to_string_pretty_fallback",
		Pattern: /to_string_pretty.*unwrap_or_else\(\|_\| "\{\}"/,
		Why: "do not write {} when pretty serialization fails",
	},
];

/** Production Rust roots scanned by the ratchets. */
const RustRoots = ["Element", "Substrate", "Container"];

/** Directories never scanned as production Rust. */
const RustIgnoreDirs = [
	"Target",
	"node_modules",
	".git",
	"Test",
	"Tests",
	"tests",
	"Generated",
	"dist",
	"Documentation",
	"fixtures",
	".turbo",
	".astro",
	"coverage",
];

function IsTestFile(Name) {
	const Lower = Name.toLowerCase();

	return (
		Lower === "test.rs" ||
		Lower === "tests.rs" ||
		Lower.endsWith("_test.rs") ||
		Lower.endsWith("_tests.rs") ||
		Lower.endsWith(".test.rs") ||
		Lower.endsWith(".tests.rs") ||
		Lower.endsWith("-test.rs") ||
		Lower.endsWith("-tests.rs")
	);
}

function CountMatches(Text, Pattern) {
	const Global = new RegExp(Pattern.source, "g");

	return (Text.match(Global) ?? []).length;
}

/** Collect the authored JSON manifests that must parse as strict JSON. */
function CollectJsonManifests(Root) {
	const Paths = new Set();
	const Add = (Path) => {
		if (IsFile(Path)) Paths.add(Path);
	};
	const ElementDirectory = join(Root, "Element");

	for (const Name of ["package.json", "tsconfig.json", "jsconfig.json", "turbo.json"]) {
		Add(join(Root, Name));
	}

	// `.vscode/land-config.json` and `settings.json` are JSONC (comments);
	// they are intentionally not part of the strict-JSON manifest set.

	if (IsDirectory(ElementDirectory)) {
		for (const Entry of readdirSync(ElementDirectory, { withFileTypes: true })) {
			if (!Entry.isDirectory()) continue;

			for (const Name of ["package.json", "tsconfig.json", "tsconfig.check.json", "jsconfig.json"]) {
				Add(join(ElementDirectory, Entry.name, Name));
			}
		}
	}

	const Mountain = join(Root, "Element/Mountain");

	for (const Name of [
		"tauri.conf.json",
		"tauri.conf.prod.json",
		"tauri.microsoftstore.conf.json",
	]) {
		Add(join(Mountain, Name));
	}

	for (const Directory of [
		join(Mountain, "capabilities"),
		join(Mountain, "gen/schemas"),
	]) {
		if (!IsDirectory(Directory)) continue;

		for (const Entry of readdirSync(Directory, { withFileTypes: true })) {
			if (Entry.isFile() && Entry.name.endsWith(".json")) {
				Add(join(Directory, Entry.name));
			}
		}
	}

	Add(join(Mountain, "Configuration/DTO.json"));
	Add(join(Root, "Element/Common/Configuration/DTO.json"));

	return [...Paths].sort();
}

/** Run the shared-framework checks; returns a report. */
export function Run(Options = {}) {
	const Root = Options.Root ?? RepoRoot;
	const Report = CreateReport(Name);
	const BaselinePath = join(Root, BaselineRelative);

	// ---- 1. .fcd reintroduction (hard zero) --------------------------------

	const FcdHits = [];
	const FcdRoots = ["Element", "Substrate", "Container", "Script", ".config", ".github"];

	for (const Directory of FcdRoots) {
		const Start = join(Root, Directory);

		if (!IsDirectory(Start)) continue;

		for (const File of WalkFiles(Start, {
			IgnoreDirs: ["Target", "node_modules", ".git", "Documentation", ".astro", ".turbo", "dist", "coverage"],
			MaxBytes: 2 * 1024 * 1024,
		})) {
			const Relative = RelativeTo(Root, File);

			// The validator itself names the forbidden extension.
			if (Relative.startsWith("Script/Validate/")) continue;

			const Text = ReadText(File);

			if (Text.includes("\u0000")) continue;

			const Match = /\.fcd\b/.exec(Text);

			if (Match) {
				FcdHits.push(`${Relative}:${Text.slice(0, Match.index).split("\n").length}`);
			}
		}
	}

	if (FcdHits.length === 0) {
		Report.Pass("no .fcd reference was reintroduced in authored trees");
	} else {
		for (const Hit of FcdHits.slice(0, 20)) {
			Report.Error(".fcd reintroduced", Hit);
		}
	}

	// ---- 2. PartZIndex stays disabled --------------------------------------

	const PayloadTable = join(
		Root,
		"Element/Rest/Configuration/Source/Rewrite/Shapes/Payload/Table/Payload_Table.rs",
	);

	if (!IsFile(PayloadTable)) {
		Report.Error("read Payload_Table.rs", `${RelativeTo(Root, PayloadTable)} is missing`);
	} else {
		const Text = ReadText(PayloadTable);
		const Disabled = Text.match(
			/const\s+Disabled\s*:\s*&\[&str\]\s*=\s*&\[([^\]]*)\]/,
		);

		Report.Check(
			"PartZIndex remains in the disabled payload rewrite list",
			Boolean(Disabled) && /"PartZIndex"/.test(Disabled[1]),
			Disabled ? `Disabled = [${Disabled[1].trim()}]` : "Disabled const not found",
		);
	}

	const BuiltRoots = [
		join(Root, "Element/Sky/Target/Static"),
		join(Root, "Element/Rest/Target/Static"),
	];
	let BuiltScanned = 0;
	const BuiltHits = [];

	for (const Directory of BuiltRoots) {
		if (!IsDirectory(Directory)) continue;

		for (const File of WalkFiles(Directory, {
			Extensions: [".js", ".mjs", ".html", ".css"],
			IgnoreDirs: ["node_modules", "Target"],
			MaxBytes: 30 * 1024 * 1024,
		})) {
			BuiltScanned++;

			const Text = ReadText(File);

			if (Text.includes("data-land-part-zindex")) {
				BuiltHits.push(RelativeTo(Root, File));
			}
		}
	}

	if (BuiltScanned === 0) {
		Report.Info(
			"built asset marker scan",
			"no Sky/Rest Static build output present; skipped",
		);
	} else if (BuiltHits.length === 0) {
		Report.Pass(
			`no data-land-part-zindex marker in ${BuiltScanned} built asset(s)`,
		);
	} else {
		for (const Hit of BuiltHits) {
			Report.Error("disabled PartZIndex marker reached built output", Hit);
		}
	}

	// ---- 3. Generated artifacts carry no placeholders ----------------------

	const PlaceholderHits = [];
	const GeneratedDirectory = join(Root, ".config/land/generated");

	for (const File of WalkFiles(GeneratedDirectory, { IgnoreDirs: [] })) {
		const Text = ReadText(File);
		const Match = /\b(?:TODO|FIXME|PLACEHOLDER|unimplemented!|todo!)\b/.exec(Text);

		if (Match) {
			PlaceholderHits.push(
				`${RelativeTo(Root, File)}: ${Match[0]}`,
			);
		}
	}

	if (PlaceholderHits.length === 0) {
		Report.Pass("generated artifacts contain no placeholder markers");
	} else {
		for (const Hit of PlaceholderHits) {
			Report.Error("placeholder in generated artifact", Hit);
		}
	}

	// ---- 4. Authored JSON manifests parse ----------------------------------

	const ManifestPaths = CollectJsonManifests(Root);
	const ManifestErrors = [];

	for (const Path of ManifestPaths) {
		const Parsed = ReadJson(Path);

		if (!Parsed.Ok) {
			ManifestErrors.push(`${RelativeTo(Root, Path)}: ${Parsed.Error}`);
		}
	}

	if (ManifestErrors.length === 0) {
		Report.Pass(`all ${ManifestPaths.length} authored JSON manifest(s) parse`);
	} else {
		for (const Error of ManifestErrors) {
			Report.Error("invalid JSON manifest", Error);
		}
	}

	// ---- 5. Layering: Substrate crates never depend on Element crates ------

	const ElementNames = new Set();
	const RootCargoPath = join(Root, "Cargo.toml");

	if (IsFile(RootCargoPath)) {
		try {
			const RootCargo = ParseToml(ReadText(RootCargoPath), "Cargo.toml");
			const WorkspaceDeps = RootCargo?.workspace?.dependencies ?? {};

			for (const [Key, Spec] of Object.entries(WorkspaceDeps)) {
				if (
					Spec &&
					typeof Spec === "object" &&
					typeof Spec.path === "string" &&
					Spec.path.startsWith("Element/")
				) {
					ElementNames.add(Key);

					if (typeof Spec.package === "string") {
						ElementNames.add(Spec.package);
					}
				}
			}
		} catch (Cause) {
			Report.Error("parse Cargo.toml for layering", Cause.message);
		}
	}

	const LayeringViolations = [];

	for (const Crate of ["Substrate"]) {
		const Directory = join(Root, Crate);

		if (!IsDirectory(Directory)) continue;

		const Manifests = WalkFiles(Directory, {
			Extensions: ["Cargo.toml"],
			IgnoreDirs: ["Target", "node_modules", "Test", "Tests", "Generated"],
			IgnoreFile: (Name) => Name !== "Cargo.toml",
		});

		for (const ManifestPath of new Set(Manifests)) {
			if (!IsFile(ManifestPath)) continue;

			let Manifest;

			try {
				Manifest = ParseToml(ReadText(ManifestPath), RelativeTo(Root, ManifestPath));
			} catch (Cause) {
				Report.Error("parse Cargo.toml for layering", Cause.message);
				continue;
			}

			const Tables = [
				Manifest.dependencies,
				Manifest["build-dependencies"],
				Manifest["dev-dependencies"],
			];

			for (const Target of Object.values(Manifest.target ?? {})) {
				if (!Target || typeof Target !== "object") continue;

				Tables.push(
					Target.dependencies,
					Target["build-dependencies"],
					Target["dev-dependencies"],
				);
			}

			for (const Table of Tables) {
				if (!Table || typeof Table !== "object") continue;

				for (const [Key, Spec] of Object.entries(Table)) {
					const PathSpec =
						Spec && typeof Spec === "object" && typeof Spec.path === "string"
							? Spec.path
							: null;

					if (
						(PathSpec && /(^|\/)Element\//.test(PathSpec)) ||
						ElementNames.has(Key)
					) {
						LayeringViolations.push(
							`${RelativeTo(Root, ManifestPath)} depends on Element crate '${Key}'${PathSpec ? ` (${PathSpec})` : ""}`,
						);
					}
				}
			}
		}
	}

	if (LayeringViolations.length === 0) {
		Report.Pass("no Substrate crate depends on an Element crate");
	} else {
		for (const Violation of LayeringViolations) {
			Report.Error("Substrate -> Element dependency", Violation);
		}
	}

	// ---- 6. Production anti-pattern ratchets -------------------------------

	const Counts = Object.fromEntries(RatchetRules.map((Rule) => [Rule.Id, 0]));
	const Samples = Object.fromEntries(RatchetRules.map((Rule) => [Rule.Id, []]));
	let RustFilesScanned = 0;

	for (const Directory of RustRoots) {
		const Start = join(Root, Directory);

		if (!IsDirectory(Start)) continue;

		for (const File of WalkFiles(Start, {
			Extensions: [".rs"],
			IgnoreDirs: RustIgnoreDirs,
			IgnoreFile: (Name) => IsTestFile(Name),
		})) {
			const Text = ReadText(File);
			const Lines = Text.split(/\r?\n/);

			RustFilesScanned++;

			for (const Rule of RatchetRules) {
				for (let Index = 0; Index < Lines.length; Index++) {
					const Matches = CountMatches(Lines[Index], Rule.Pattern);

					if (Matches === 0) continue;

					Counts[Rule.Id] += Matches;

					if (Samples[Rule.Id].length < 5) {
						Samples[Rule.Id].push(
							`${RelativeTo(Root, File)}:${Index + 1}`,
						);
					}
				}
			}
		}
	}

	Report.Info("rust scan", `${RustFilesScanned} production Rust file(s) scanned`);

	if (Options.UpdateBaseline) {
		WriteJson(BaselinePath, {
			GeneratedBy:
				"node Script/Validate/CheckSharedFramework.mjs --UpdateBaseline",
			Note: "Per-rule occurrence counts for production Rust outside tests. Lowering a count is progress; re-run --UpdateBaseline to lock it in.",
			Rules: Counts,
			Schema: 1,
		});
		Report.Info("baseline updated", BaselineRelative);

		return Report;
	}

	let Baseline = null;

	if (IsFile(BaselinePath)) {
		const Parsed = ReadJson(BaselinePath);

		if (Parsed.Ok) {
			Baseline = Parsed.Value?.Rules ?? {};
		} else {
			Report.Error("parse ratchet baseline", Parsed.Error);
		}
	} else {
		Report.Warn(
			"ratchet baseline",
			`${BaselineRelative} is missing; run --UpdateBaseline to create it`,
		);
	}

	for (const Rule of RatchetRules) {
		const Count = Counts[Rule.Id];
		const Allowed = Baseline ? Number(Baseline[Rule.Id] ?? 0) : null;

		if (Allowed === null) {
			Report.Warn(
				`ratchet ${Rule.Id}`,
				`${Count} occurrence(s); no baseline (${Rule.Why})`,
			);
			continue;
		}

		if (Count > Allowed) {
			Report.Error(
				`ratchet ${Rule.Id} regressed`,
				`${Count} occurrence(s) > baseline ${Allowed} (+${Count - Allowed}); ${Rule.Why}; samples: ${Sample(Samples[Rule.Id])}`,
			);
		} else if (Count < Allowed) {
			Report.Info(
				`ratchet ${Rule.Id}`,
				`debt reduced: ${Count} < baseline ${Allowed}; run --UpdateBaseline to lock it in`,
			);
		} else {
			Report.Pass(`ratchet ${Rule.Id} unchanged (${Count})`);
		}
	}

	return Report;
}

const IsMain =
	Boolean(process.argv[1]) &&
	import.meta.url === pathToFileURL(process.argv[1]).href;

if (IsMain) {
	Main({
		Booleans: ["UpdateBaseline"],
		Name,
		Run,
		Usage: "Usage: node Script/Validate/CheckSharedFramework.mjs [--Strict] [--Json] [--UpdateBaseline]",
	});
}
