#!/usr/bin/env node
/**
 * # Script/Validate/CheckDefines: compile-time define and DCE static checks
 *
 * Sources of truth:
 * - `Element/Common/Configuration/Source/Runtime/Build/Define/Table.rs`
 *   (`Build::Define::Table`, 11 entries) and its generated TS mirror
 *   `Element/Wind/Source/Configuration/Defines.ts`.
 * - `Element/Sky/astro.config.ts` `vite.define`: the shared vocabulary, the
 *   baked route (`__LAND_ROUTE__`), the shim level (`__LandTier_Shim__`) and
 *   one `import.meta.env.Tier<Capability>` literal per `BakedRoute.Tiers` key.
 *
 * Checks:
 * 1. Wind's generated DefineTable equals Common's Rust table (no manual drift).
 * 2. `ResolveDefines` keeps the `__LAND_DEFINES__` passthrough and emits literal
 *    strings (not runtime lookups) for every kind.
 * 3. Sky's `define` block spreads `ResolveDefines`, emits `__LAND_ROUTE__`,
 *    `__LandTier_Shim__` (with a `None` fallback) and the Tier map derived from
 *    the static `BakedRoute.Tiers` table.
 * 4. Client runtime modules never read `process.env` or dynamic/bracket
 *    `import.meta.env[...]`; dotted `import.meta.env.X` is limited to Vite
 *    built-ins, the shared define keys and `Tier<Capability>`.
 * 5. `globalThis.__LandTiers` reads in runtime modules stay inside a `__DEV__`
 *    guard; only the two build-time route resolvers may read it ungated.
 *
 * Build-output DCE/budget verification lives in `CheckBundleDce.mjs`.
 *
 *   node Script/Validate/CheckDefines.mjs [--Strict] [--Json]
 */
import { join } from "node:path";
import { pathToFileURL } from "node:url";
import {
	ExtractDefineTable,
	ExtractImportMetaEnv,
	ExtractProcessEnv,
	ExtractRustDefineTable,
	MaskStrings,
	StripComments,
} from "./lib/Extract.mjs";
import { CreateReport, Main } from "./lib/Harness.mjs";
import {
	IsDirectory,
	IsFile,
	LineAt,
	ReadText,
	RelativeTo,
	RepoRoot,
	WalkFiles,
} from "./lib/Repository.mjs";

export const Name = "defines";

/** Vite built-ins that are always safe to read. */
const ViteBuiltins = new Set(["BASE_URL", "DEV", "MODE", "PROD", "SSR"]);

/** Build-time Node modules in Sky allowed to read `process.env`. */
const SkyBuildTimePrefixes = [
	"Source/Function/BuildWithMemory.js",
	"Source/Function/Debug/",
	"Source/Function/Shared/",
	"Source/Function/RestBundle/",
	"Source/Shell/RouteShell",
	"Source/pages/",
	"Source/TestHarness/",
];

/** Modules that run only at build time and may read injected tiers ungated. */
const BuildOnlyTierReaders = new Set([
	"Element/Wind/Source/Configuration/Route/Resolve/ResolveRoute.ts",
	"Element/Wind/Source/Configuration/Route/Resolve/TiersOf.ts",
]);

/** Client source trees scanned for env access. */
const ClientTrees = [
	{
		Directory: "Element/Sky/Source",
		Extensions: [".ts", ".tsx", ".js", ".jsx", ".mjs", ".astro"],
		ForbidProcessEnv: true,
	},
	{
		Directory: "Element/Wind/Source",
		Extensions: [".ts", ".tsx", ".js", ".jsx", ".mjs"],
		ForbidProcessEnv: false,
	},
	{
		Directory: "Element/Worker/Source",
		Extensions: [".ts", ".tsx", ".js", ".jsx", ".mjs"],
		ForbidProcessEnv: false,
	},
];

/** Run the compile-time define checks; returns a report. */
export function Run(Options = {}) {
	const Root = Options.Root ?? RepoRoot;
	const Report = CreateReport(Name);

	const RustTablePath = join(
		Root,
		"Element/Common/Configuration/Source/Runtime/Build/Define/Table.rs",
	);
	const TsTablePath = join(
		Root,
		"Element/Wind/Source/Configuration/Defines.ts",
	);
	const AstroPath = join(Root, "Element/Sky/astro.config.ts");

	// ---- 1. Shared define table: Rust source vs generated TS mirror --------

	let TsEntries = [];
	let EnvKeys = new Set();

	if (!IsFile(RustTablePath)) {
		Report.Error(
			"read Build::Define::Table",
			`${RelativeTo(Root, RustTablePath)} is missing`,
		);
	} else {
		const RustEntries = ExtractRustDefineTable(ReadText(RustTablePath));

		Report.Check(
			"Build::Define::Table exposes the shared define vocabulary",
			RustEntries.length === 11,
			`found ${RustEntries.length} entries`,
		);

		if (!IsFile(TsTablePath)) {
			Report.Error(
				"read Wind Defines.ts",
				`${RelativeTo(Root, TsTablePath)} is missing`,
			);
		} else {
			const TsText = ReadText(TsTablePath);

			TsEntries = ExtractDefineTable(TsText);

			for (const Entry of TsEntries) {
				if (Entry.Define.startsWith("import.meta.env.")) {
					EnvKeys.add(Entry.Define.slice("import.meta.env.".length));
				}

				EnvKeys.add(Entry.Env);
			}

			const RustMap = new Map(
				RustEntries.map((Each) => [Each.Define, Each]),
			);
			const TsMap = new Map(TsEntries.map((Each) => [Each.Define, Each]));
			const Missing = [...RustMap.keys()].filter((Key) => !TsMap.has(Key));
			const Extra = [...TsMap.keys()].filter((Key) => !RustMap.has(Key));
			const Mismatched = [];

			for (const [Define, RustRow] of RustMap) {
				const TsRow = TsMap.get(Define);

				if (!TsRow) continue;

				for (const Field of ["Env", "Default", "Kind"]) {
					if (RustRow[Field] !== TsRow[Field]) {
						Mismatched.push(
							`${Define}.${Field}: rust '${RustRow[Field]}' != ts '${TsRow[Field]}'`,
						);
					}
				}
			}

			Report.Check(
				"Wind's generated DefineTable mirrors Build::Define::Table (same keys, env, default, kind)",
				Missing.length === 0 &&
					Extra.length === 0 &&
					Mismatched.length === 0 &&
					RustEntries.length === TsEntries.length,
				`missing=[${Missing.join(", ")}] extra=[${Extra.join(", ")}] mismatched=[${Mismatched.join("; ")}]`,
			);

			// ResolveDefines invariants: literals at build time, passthrough verbatim.
			const ResolveChecks = [
				[
					"ResolveDefines passes __LAND_DEFINES__ through verbatim via JSON.parse",
					/Env\[\s*"__LAND_DEFINES__"\s*\]/.test(TsText) &&
						/JSON\.parse\(\s*Raw\s*\)/.test(TsText),
				],
				[
					"ResolveDefines iterates the shared DefineTable",
					/for\s*\(\s*const\s+Row\s+of\s+DefineTable\s*\)/.test(TsText),
				],
				[
					"ResolveDefines emits __DEV__ as a bare boolean string",
					/Out\[\s*Row\.Define\s*\]\s*=\s*String\(\s*Dev\s*\)/.test(TsText),
				],
				[
					"ResolveDefines emits __INCREMENT__ as a JSON string literal",
					/Out\[\s*Row\.Define\s*\]\s*=\s*JSON\.stringify\(\s*Increment\s*\)/.test(
						TsText,
					),
				],
				[
					"ResolveDefines emits Env defines as JSON.stringify(Env[Row.Env] ?? Row.Default)",
					/Out\[\s*Row\.Define\s*\]\s*=\s*JSON\.stringify\(\s*Env\[\s*Row\.Env\s*\]\s*\?\?\s*Row\.Default\s*\)/.test(
						TsText,
					),
				],
			];

			for (const [Label, Condition] of ResolveChecks) {
				Report.Check(Label, Condition);
			}
		}
	}

	// ---- 2. Sky astro.config.ts define block ------------------------------

	if (!IsFile(AstroPath)) {
		Report.Error(
			"read Sky astro.config.ts",
			`${RelativeTo(Root, AstroPath)} is missing`,
		);
	} else {
		const Astro = ReadText(AstroPath);
		const DefineAt = Astro.indexOf("define: {");

		if (DefineAt === -1) {
			Report.Error(
				"Sky astro.config.ts define block",
				"no `define: {` block found",
			);
		} else {
			const DefineSlice = Astro.slice(DefineAt, DefineAt + 6000);

			Report.Check(
				"Sky define block spreads ResolveDefines(process.env)",
				/\.\.\.ResolveDefines\(\s*process\.env\s*\)/.test(DefineSlice),
			);
			Report.Check(
				"Sky define block emits __LAND_ROUTE__ as JSON.stringify(BakedRoute)",
				/__LAND_ROUTE__\s*:\s*JSON\.stringify\(\s*BakedRoute\s*\)/.test(
					DefineSlice,
				),
			);
			Report.Check(
				"Sky define block emits __LandTier_Shim__ as JSON.stringify(BakedTierShim)",
				/__LandTier_Shim__\s*:\s*JSON\.stringify\(\s*BakedTierShim\s*\)/.test(
					DefineSlice,
				),
			);
			Report.Check(
				"Sky define block maps every BakedRoute.Tiers key to import.meta.env.Tier<Capability>",
				/Object\.entries\(\s*BakedRoute\.Tiers\s*\)/.test(DefineSlice) &&
					/import\.meta\.env\.Tier\$\{\s*Capability\s*\}/.test(DefineSlice),
			);
		}

		Report.Check(
			"BakedRoute is resolved at build time from ResolveRoute(process.env)",
			/BakedRoute\s*=\s*ResolveRoute\(\s*process\.env\s*\)/.test(Astro),
		);
		Report.Check(
			"BakedTierShim falls back to 'None' so a missing shim folds IsEnabled to false",
			/BakedTierShim\s*=\s*\(?\s*BakedRoute\.Tiers\[\s*"Shim"\s*\]\s*\?\?\s*"None"\s*\)?/.test(
				Astro,
			),
		);
	}

	// ---- 3. Client modules: no runtime env reads --------------------------

	const AllowedEnvKeys = new Set([...ViteBuiltins, ...EnvKeys]);
	const IsTierKey = (Key) => /^Tier[A-Za-z0-9]+$/.test(Key);
	let ScannedFiles = 0;
	const Violations = [];

	for (const Tree of ClientTrees) {
		const Directory = join(Root, Tree.Directory);

		if (!IsDirectory(Directory)) continue;

		for (const File of WalkFiles(Directory, {
			Extensions: Tree.Extensions,
			IgnoreDirs: ["Target", "node_modules", "Generated", "Test", "TestHarness", "dist"],
			IgnoreFile: (Name) => /\.(test|spec)\.[cm]?[jt]sx?$/.test(Name),
		})) {
			const Relative = RelativeTo(Root, File);
			const Text = ReadText(File);
			const Stripped = StripComments(Text);

			ScannedFiles++;

			if (Tree.ForbidProcessEnv) {
				// Allowlist prefixes are relative to `Element/Sky/` (the
				// build-time module layout), not to `Source/`.
				const RelativeToTree = Relative.slice("Element/Sky/".length);
				const Allowed = SkyBuildTimePrefixes.some((Prefix) =>
					RelativeToTree.startsWith(Prefix),
				);

				if (!Allowed) {
					for (const Offset of ExtractProcessEnv(Stripped)) {
						Violations.push(
							`${Relative}:${LineAt(Stripped, Offset)} process.env read in a client runtime module`,
						);
					}
				}
			}

			for (const Access of ExtractImportMetaEnv(Stripped)) {
				const Where = `${Relative}:${LineAt(Stripped, Access.index)}`;

				if (Access.kind === "bracket") {
					Violations.push(
						`${Where} bracket import.meta.env["${Access.key}"] is forbidden; use a dotted define key`,
					);
					continue;
				}

				if (Access.kind === "dynamic") {
					Violations.push(
						`${Where} dynamic import.meta.env[expr] is forbidden; use a statically substituted key`,
					);
					continue;
				}

				if (Access.kind !== "dot") continue;

				if (!AllowedEnvKeys.has(Access.key) && !IsTierKey(Access.key)) {
					Violations.push(
						`${Where} import.meta.env.${Access.key} is not a build-time define, Vite built-in or Tier<Capability>`,
					);
				}
			}
		}
	}

	Report.Check(
		"client modules were scanned for runtime env reads",
		ScannedFiles > 0,
		`${ScannedFiles} file(s) scanned`,
	);

	if (Violations.length === 0) {
		Report.Pass(
			"no forbidden process.env or dynamic/bracket import.meta.env reads in client runtime modules",
		);
	} else {
		for (const Violation of Violations.slice(0, 40)) {
			Report.Error("client runtime env access", Violation);
		}

		if (Violations.length > 40) {
			Report.Error(
				"client runtime env access",
				`… +${Violations.length - 40} more`,
			);
		}
	}

	// ---- 4. __LandTiers reads stay behind the __DEV__ guard ----------------

	const GatingViolations = [];
	let TierReads = 0;

	for (const Tree of ClientTrees) {
		const Directory = join(Root, Tree.Directory);

		for (const File of WalkFiles(Directory, {
			Extensions: Tree.Extensions,
			IgnoreDirs: ["Target", "node_modules", "Generated", "Test", "TestHarness", "dist"],
			IgnoreFile: (Name) => /\.(test|spec)\.[cm]?[jt]sx?$/.test(Name),
		})) {
			const Relative = RelativeTo(Root, File);

			if (BuildOnlyTierReaders.has(Relative)) continue;

			const Text = ReadText(File);

			if (!Text.includes("__LandTiers")) continue;

			const Masked = MaskStrings(StripComments(Text));

			for (const Match of Masked.matchAll(/\.\s*__LandTiers\b/g)) {
				TierReads++;

				const Before = Masked.slice(Math.max(0, Match.index - 500), Match.index);

				if (!/__DEV__/.test(Before)) {
					GatingViolations.push(
						`${Relative}:${LineAt(Masked, Match.index)} reads globalThis.__LandTiers without a __DEV__ guard in the preceding 500 characters`,
					);
				}
			}
		}
	}

	if (GatingViolations.length === 0) {
		Report.Pass(
			`all ${TierReads} runtime __LandTiers read(s) are inside a __DEV__ guard (build-time resolvers excluded)`,
		);
	} else {
		for (const Violation of GatingViolations) {
			Report.Error("ungated __LandTiers runtime read", Violation);
		}
	}

	Report.Info(
		"define inventory",
		`${TsEntries.length} shared define(s), ${EnvKeys.size} allowed env key(s), ${ScannedFiles} client file(s) scanned`,
	);

	return Report;
}

const IsMain =
	Boolean(process.argv[1]) &&
	import.meta.url === pathToFileURL(process.argv[1]).href;

if (IsMain) {
	Main({
		Name,
		Run,
		Usage: "Usage: node Script/Validate/CheckDefines.mjs [--Strict] [--Json] [--Quiet]",
	});
}
