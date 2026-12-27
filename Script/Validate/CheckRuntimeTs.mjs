#!/usr/bin/env node
/**
 * # Script/Validate/CheckRuntimeTs: no runtime TypeScript parsing/transpiling
 *
 * TypeScript → JavaScript conversion must happen at build time (OXC/tsrs are
 * build tools; the runtime consumes precompiled `Script!` output and baked
 * defines). This validator derives the facts from the manifests and source,
 * never from a hand-maintained key list:
 *
 * 1. Dependency closure: walk the NORMAL `[dependencies]` (plus
 *    `[target.*.dependencies]`) of workspace members from `Element/Mountain`
 *    (the runtime binary) and report every parser/compiler-family crate
 *    (`oxc_*`, `tsrs_*`, `Syntactic`, `Style`, `Eliminate`, `Typecheck`,
 *    `Compile`) reachable in the closure, with the chain that pulls it in.
 *    `[build-dependencies]` and `[dev-dependencies]` are not followed.
 * 2. Runtime source: scan `Element/Mountain/Configuration/Source` for calls
 *    into those crates or `Script::Bind(` / `Rest::Transpile`. Non-debug
 *    runtime call sites are errors; debug-host/DebugREPL call sites and the
 *    `Library/Script.rs` wrapper are warnings (confirm they are cfg-gated out
 *    of product builds).
 * 3. Client runtime modules (Sky/Wind/Worker/Cocoon source and Sky Public)
 *    must not import or invoke `typescript`, `@babel/parser`, `@swc/core` or
 *    transpile APIs; and runtime `dependencies` must not ship `typescript`.
 *
 *   node Script/Validate/CheckRuntimeTs.mjs [--Strict] [--Json]
 */
import { readdirSync } from "node:fs";
import { join } from "node:path";
import { pathToFileURL } from "node:url";
import { StripComments } from "./lib/Extract.mjs";
import { CreateReport, Main } from "./lib/Harness.mjs";
import {
	IsDirectory,
	IsFile,
	LineAt,
	ReadJson,
	ReadText,
	RelativeTo,
	RepoRoot,
	WalkFiles,
} from "./lib/Repository.mjs";
import { ParseToml } from "./lib/Toml.mjs";

export const Name = "runtime-ts";

/** Crates whose job is parsing/transpiling/type-checking TypeScript. */
const ParserFamily = /^(?:oxc_|tsrs_)/;
const ParserCrates = new Set([
	"Compile",
	"Eliminate",
	"Style",
	"Syntactic",
	"Typecheck",
]);

/** Client trees scanned for runtime TS compile/parse APIs. */
const ClientRoots = [
	"Element/Sky/Source",
	"Element/Sky/Public",
	"Element/Wind/Source",
	"Element/Worker/Source",
	"Element/Cocoon/Source",
];

/** Package manifests whose runtime dependencies must not ship TypeScript. */
const RuntimePackages = [
	"Element/Sky/package.json",
	"Element/Wind/package.json",
	"Element/Worker/package.json",
	"Element/Cocoon/package.json",
	"Element/Rest/package.json",
];

/** Runtime patterns that mean TypeScript is being parsed/compiled in-process. */
const RuntimeTsPatterns = [
	{ Id: "typescript import", Pattern: /\bfrom\s+["']typescript["']/ },
	{ Id: "typescript require", Pattern: /\brequire\(\s*["']typescript["']\s*\)/ },
	{ Id: "typescript dynamic import", Pattern: /\bimport\(\s*["']typescript["']\s*\)/ },
	{ Id: "transpileModule", Pattern: /\btranspileModule\s*\(/ },
	{ Id: "ts.transpile", Pattern: /\bts\.transpile(?:Module)?\s*\(/ },
	{ Id: "ts.createSourceFile", Pattern: /\bts\.createSourceFile\s*\(/ },
	{ Id: "ts.createProgram", Pattern: /\bts\.createProgram\s*\(/ },
	{ Id: "createLanguageService", Pattern: /\bcreateLanguageService\s*\(/ },
	{ Id: "@babel/parser import", Pattern: /\bfrom\s+["']@babel\/parser["']/ },
	{ Id: "@swc/core import", Pattern: /\bfrom\s+["']@swc\/core["']/ },
	{ Id: "esbuild.transform", Pattern: /\besbuild\.transform(?:Sync)?\s*\(/ },
];

/** Rust calls in runtime source that parse/bind/emit TypeScript at runtime. */
const RuntimeRustPatterns = [
	{
		Id: "Syntactic/Style/Eliminate/oxc/tsrs call",
		Pattern: /\b(?:Syntactic|Style|Eliminate|Typecheck|oxc_[a-z0-9_]+|tsrs_[a-z0-9_]+)::/g,
	},
	{ Id: "Script::Bind call", Pattern: /\bScript::Bind\s*\(/g },
	{ Id: "Rest::Transpile call", Pattern: /\bRest::Transpile\b/g },
];

function IsParserFamily(Name) {
	return ParserFamily.test(Name) || ParserCrates.has(Name);
}

/** Run the runtime TypeScript checks; returns a report. */
export function Run(Options = {}) {
	const Root = Options.Root ?? RepoRoot;
	const Report = CreateReport(Name);

	// ---- 1. Mountain normal-dependency closure -----------------------------

	const RootCargoPath = join(Root, "Cargo.toml");
	let RootCargo = null;

	if (IsFile(RootCargoPath)) {
		try {
			RootCargo = ParseToml(ReadText(RootCargoPath), "Cargo.toml");
		} catch (Cause) {
			Report.Error("parse Cargo.toml", Cause.message);
		}
	}

	const WorkspaceDeps = RootCargo?.workspace?.dependencies ?? {};
	const AliasToPackage = new Map();

	for (const [Alias, Spec] of Object.entries(WorkspaceDeps)) {
		const PackageName =
			Spec && typeof Spec === "object" && typeof Spec.package === "string"
				? Spec.package
				: Alias;

		AliasToPackage.set(Alias, PackageName);
	}

	const Members = Array.isArray(RootCargo?.workspace?.members)
		? RootCargo.workspace.members.filter((Each) => typeof Each === "string")
		: [];
	const Crates = new Map();

	for (const Member of Members) {
		const ManifestPath = join(Root, Member, "Cargo.toml");

		if (!IsFile(ManifestPath)) continue;

		let Manifest;

		try {
			Manifest = ParseToml(ReadText(ManifestPath), `${Member}/Cargo.toml`);
		} catch (Cause) {
			Report.Error(`parse ${Member}/Cargo.toml`, Cause.message);
			continue;
		}

		const PackageName = Manifest?.package?.name;

		if (typeof PackageName !== "string") continue;

		const NormalDeps = new Set();

		for (const Table of [
			Manifest.dependencies,
			...Object.values(Manifest.target ?? {}).map(
				(Each) => Each?.dependencies,
			),
		]) {
			if (!Table || typeof Table !== "object") continue;

			for (const Key of Object.keys(Table)) {
				NormalDeps.add(AliasToPackage.get(Key) ?? Key);
			}
		}

		Crates.set(PackageName, { NormalDeps, Relative: Member });
	}

	const Start = "Mountain";

	if (!Crates.has(Start)) {
		Report.Error(
			"Element/Mountain is a workspace member",
			`'${Start}' not found in Cargo.toml [workspace].members`,
		);
	} else {
		const Parents = new Map();
		const Seen = new Set([Start]);
		const Queue = [Start];

		while (Queue.length > 0) {
			const Current = Queue.shift();
			const Crate = Crates.get(Current);

			if (!Crate) continue;

			for (const Dependency of Crate.NormalDeps) {
				if (Seen.has(Dependency)) continue;

				Seen.add(Dependency);
				Parents.set(Dependency, Current);
				Queue.push(Dependency);
			}
		}

		const ParserHits = [];

		for (const Name of Seen) {
			if (!IsParserFamily(Name)) continue;

			const Chain = [];

			for (let At = Name; At; At = Parents.get(At)) {
				Chain.unshift(At);
			}

			ParserHits.push({ Chain, Name });
		}

		if (ParserHits.length === 0) {
			Report.Pass(
				"Mountain's normal dependency closure contains no TypeScript parser/compiler crate",
			);
		} else {
			for (const Hit of ParserHits.sort((A, B) => A.Name.localeCompare(B.Name))) {
				Report.Warn(
					"TypeScript parser crate in Mountain runtime dependency closure",
					`${Hit.Name} <- ${Hit.Chain.join(" -> ")}; move the use to [build-dependencies] or a build-time precompile so product binaries do not link it`,
				);
			}
		}

		Report.Info(
			"dependency closure",
			`${Seen.size} crate(s) reachable from Mountain through normal [dependencies]`,
		);
	}

	// ---- 2. Mountain runtime source calls ----------------------------------

	const RuntimeSource = join(Root, "Element/Mountain/Configuration/Source");
	const RuntimeFindings = [];
	const RuntimeLines = new Map();

	for (const File of WalkFiles(RuntimeSource, {
		Extensions: [".rs"],
		IgnoreDirs: ["Target", "node_modules", "Generated", "Test", "Tests", "tests", "Documentation"],
		IgnoreFile: (FileName) => /(?:^|[_\-.])(?:tests?)\.rs$/i.test(FileName),
	})) {
		const Relative = RelativeTo(Root, File);
		const Stripped = StripComments(ReadText(File));

		for (const Pattern of RuntimeRustPatterns) {
			for (const Match of Stripped.matchAll(Pattern.Pattern)) {
				const Line = LineAt(Stripped, Match.index);
				const Key = `${Relative}:${Line}`;

				if (RuntimeLines.has(Key)) continue;

				RuntimeLines.set(Key, true);

				const IsDebugHost = /\/Binary\/Host\/Debug(?:REPL)?\//.test(Relative);
				const IsWrapper = Relative.endsWith("/Library/Script.rs");

				RuntimeFindings.push({
					Id: Pattern.Id,
					IsDebugHost,
					IsWrapper,
					Relative,
					Line,
				});
			}
		}
	}

	if (RuntimeFindings.length === 0) {
		Report.Pass(
			"Mountain runtime source has no TypeScript parse/bind/transpile call sites",
		);
	} else {
		for (const Finding of RuntimeFindings) {
			const Where = `${Finding.Relative}:${Finding.Line} (${Finding.Id})`;

			if (Finding.IsDebugHost) {
				Report.Warn(
					"debug-host runtime TypeScript bind",
					`${Where}: confirm this module is cfg-gated out of product builds`,
				);
			} else if (Finding.IsWrapper) {
				Report.Warn(
					"runtime TypeScript bind wrapper",
					`${Where}: exposes OXC parse/bind/emit to runtime callers; prefer build-time binding (Build/Scripts.rs)`,
				);
			} else {
				Report.Error(
					"runtime TypeScript parse/bind/transpile in product runtime source",
					Where,
				);
			}
		}
	}

	// ---- 3. Client runtime modules and package dependencies ----------------

	const ClientViolations = [];
	let ClientFiles = 0;

	for (const RootRelative of ClientRoots) {
		const Directory = join(Root, RootRelative);

		if (!IsDirectory(Directory)) continue;

		for (const File of WalkFiles(Directory, {
			Extensions: [".ts", ".tsx", ".js", ".jsx", ".mjs", ".cjs", ".astro"],
			IgnoreDirs: ["Target", "node_modules", "Generated", "Test", "TestHarness", "tests", "dist", "Documentation"],
			IgnoreFile: (Name) => /\.(?:test|spec)\.[cm]?[jt]sx?$/.test(Name),
		})) {
			const Relative = RelativeTo(Root, File);
			const Stripped = StripComments(ReadText(File));

			ClientFiles++;

			for (const Pattern of RuntimeTsPatterns) {
				const Match = Pattern.Pattern.exec(Stripped);

				if (Match) {
					ClientViolations.push(
						`${Relative}:${LineAt(Stripped, Match.index)} ${Pattern.Id}`,
					);
				}
			}
		}
	}

	Report.Check(
		"client runtime modules were scanned for TypeScript parsing APIs",
		ClientFiles > 0,
		`${ClientFiles} file(s) scanned`,
	);

	if (ClientViolations.length === 0) {
		Report.Pass(
			"no client runtime module imports typescript/@babel/parser/@swc/core or calls a transpile API",
		);
	} else {
		for (const Violation of ClientViolations) {
			Report.Error("runtime TypeScript compile/parse in client module", Violation);
		}
	}

	for (const Relative of RuntimePackages) {
		const Path = join(Root, Relative);

		if (!IsFile(Path)) continue;

		const Parsed = ReadJson(Path);

		if (!Parsed.Ok) {
			Report.Error(`parse ${Relative}`, Parsed.Error);
			continue;
		}

		const Dependencies = Parsed.Value?.dependencies ?? {};
		const Offenders = ["typescript", "@babel/parser", "@swc/core", "esbuild"].filter(
			(Each) => Each in Dependencies,
		);

		if (Offenders.length === 0) {
			Report.Pass(
				`${Relative} runtime dependencies do not ship a TypeScript parser/transpiler`,
			);
		} else {
			for (const Offender of Offenders) {
				Report.Warn(
					"TypeScript parser/transpiler in runtime dependencies",
					`${Relative}: '${Offender}' is a runtime dependency; move it to devDependencies or precompile`,
				);
			}
		}
	}

	return Report;
}

const IsMain =
	Boolean(process.argv[1]) &&
	import.meta.url === pathToFileURL(process.argv[1]).href;

if (IsMain) {
	Main({
		Name,
		Run,
		Usage: "Usage: node Script/Validate/CheckRuntimeTs.mjs [--Strict] [--Json] [--Quiet]",
	});
}
