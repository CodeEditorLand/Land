#!/usr/bin/env node
/**
 * # Script/Validate/CheckBundleDce: post-build bundle budget and DCE marker check
 *
 * Scans built Sky/Rest Static assets (when present) for:
 *
 * - budget: total JS bytes, largest files, optional `--MaxTotalBytes` and
 *   `--MaxFileBytes` gates;
 * - dead-code-elimination markers that must not survive into a product
 *   client bundle: `globalThis.__LandTiers` / `.__LandTiers`, the
 *   `__LAND_DEFINES__` provider-map key, unresolved `import.meta.env`, and
 *   `process.env`.
 *
 * The build output is optional: with no artifacts the check reports a skip
 * (or fails with `--Require`). Marker hits are warnings by default because the
 * tree may hold a debug build; `--Strict` or `--Production` makes them fail.
 *
 *   node Script/Validate/CheckBundleDce.mjs [--Dir <path>] [--MaxTotalBytes <n>]
 *       [--MaxFileBytes <n>] [--Require] [--Production] [--Strict] [--Json]
 */
import { statSync } from "node:fs";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { CreateReport, Main } from "./lib/Harness.mjs";
import {
	IsDirectory,
	ReadText,
	RelativeTo,
	RepoRoot,
	WalkFiles,
} from "./lib/Repository.mjs";

export const Name = "bundle-dce";

/** Built output directories, relative to the repository root. */
const DefaultDirectories = [
	"Element/Sky/Target/Static",
	"Element/Rest/Target/Static",
];

/** Markers that should be folded out of a product client bundle. */
const ForbiddenMarkers = [
	{
		Id: "runtime_tiers_injection",
		Pattern: /(?:globalThis\s*\.\s*|\.)__LandTiers\b/g,
		Why: "globalThis.__LandTiers must be folded out by the __DEV__ guard",
	},
	{
		Id: "provider_define_map",
		Pattern: /__LAND_DEFINES__/g,
		Why: "the __LAND_DEFINES__ provider map is build-time only",
	},
	{
		Id: "unresolved_import_meta_env",
		Pattern: /import\.meta\.env/g,
		Why: "import.meta.env must be statically replaced by the bundler define",
	},
	{
		Id: "process_env_in_client",
		Pattern: /\bprocess\.env\b/g,
		Why: "client modules must not read process.env",
	},
];

function HumanBytes(Bytes) {
	if (Bytes < 1024) return `${Bytes} B`;

	if (Bytes < 1024 * 1024) return `${(Bytes / 1024).toFixed(1)} KiB`;

	return `${(Bytes / (1024 * 1024)).toFixed(2)} MiB`;
}

/** Run the bundle DCE/budget check; returns a report. */
export function Run(Options = {}) {
	const Root = Options.Root ?? RepoRoot;
	const Report = CreateReport(Name);
	const Explicit = Options.Dir ? [resolve(Root, String(Options.Dir))] : null;
	const Directories = (Explicit ?? DefaultDirectories.map((Each) => join(Root, Each))).filter(
		(Directory) => IsDirectory(Directory),
	);
	const Strict = Boolean(Options.Strict || Options.Production);
	const MaxTotalBytes =
		Options.MaxTotalBytes !== undefined ? Number(Options.MaxTotalBytes) : null;
	const MaxFileBytes =
		Options.MaxFileBytes !== undefined ? Number(Options.MaxFileBytes) : null;

	if (Directories.length === 0) {
		if (Options.Require) {
			Report.Error(
				"built Sky/Rest Static output",
				`no build output found at ${(Explicit ?? DefaultDirectories).join(", ")}; --Require was set`,
			);
		} else {
			Report.Info(
				"built Sky/Rest Static output",
				"none present; bundle budget/DCE marker scan skipped (run after a build)",
			);
		}

		return Report;
	}

	const Files = [];
	let TotalBytes = 0;
	let Scanned = 0;
	let OversizedSkipped = 0;
	const Hits = [];

	for (const Directory of Directories) {
		for (const File of WalkFiles(Directory, {
			Extensions: [".js", ".mjs", ".html"],
			IgnoreDirs: ["node_modules", "Target", "assets/maps"],
			MaxBytes: 40 * 1024 * 1024,
		})) {
			const Relative = RelativeTo(Root, File);
			let Size = 0;

			try {
				Size = statSync(File).size;
			} catch {
				continue;
			}

			Files.push({ Bytes: Size, Relative });
			TotalBytes += Size;
			Scanned++;

			const Text = ReadText(File);

			for (const Marker of ForbiddenMarkers) {
				const Matches = [...Text.matchAll(Marker.Pattern)];

				if (Matches.length === 0) continue;

				Hits.push({
					Count: Matches.length,
					Id: Marker.Id,
					Relative,
					Why: Marker.Why,
				});
			}
		}
	}

	// WalkFiles skips files above MaxBytes silently; note the cap for transparency.
	if (Scanned === 0) {
		Report.Info(
			"bundle scan",
			`no .js/.mjs/.html assets under ${Directories.map((Each) => RelativeTo(Root, Each)).join(", ")}`,
		);

		return Report;
	}

	const Largest = [...Files].sort((A, B) => B.Bytes - A.Bytes).slice(0, 8);

	Report.Info(
		"bundle size",
		`${Scanned} asset(s), ${HumanBytes(TotalBytes)} total; largest: ${Largest.map((Each) => `${Each.Relative} (${HumanBytes(Each.Bytes)})`).join(", ")}`,
	);

	if (MaxTotalBytes !== null) {
		if (!Number.isFinite(MaxTotalBytes) || MaxTotalBytes <= 0) {
			Report.Error("--MaxTotalBytes", `invalid value '${Options.MaxTotalBytes}'`);
		} else if (TotalBytes > MaxTotalBytes) {
			Report.Error(
				"bundle total budget",
				`${TotalBytes} bytes > budget ${MaxTotalBytes} bytes (${HumanBytes(TotalBytes)} vs ${HumanBytes(MaxTotalBytes)})`,
			);
		} else {
			Report.Pass(
				`bundle total ${HumanBytes(TotalBytes)} within budget ${HumanBytes(MaxTotalBytes)}`,
			);
		}
	}

	if (MaxFileBytes !== null) {
		if (!Number.isFinite(MaxFileBytes) || MaxFileBytes <= 0) {
			Report.Error("--MaxFileBytes", `invalid value '${Options.MaxFileBytes}'`);
		} else {
			const Over = Files.filter((Each) => Each.Bytes > MaxFileBytes);

			if (Over.length === 0) {
				Report.Pass(
					`every asset is within the per-file budget ${HumanBytes(MaxFileBytes)}`,
				);
			} else {
				for (const Each of Over) {
					Report.Error(
						"bundle per-file budget",
						`${Each.Relative}: ${HumanBytes(Each.Bytes)} > ${HumanBytes(MaxFileBytes)}`,
					);
				}
			}
		}
	}

	if (Hits.length === 0) {
		Report.Pass(
			`no DCE marker (${ForbiddenMarkers.map((Each) => Each.Id).join(", ")}) survives in ${Scanned} built asset(s)`,
		);
	} else {
		for (const Hit of Hits) {
			const Message = `${Hit.Relative}: ${Hit.Count} x ${Hit.Id} — ${Hit.Why}`;

			if (Strict) Report.Error("DCE marker survives in bundle", Message);
			else {
				Report.Warn(
					"DCE marker survives in bundle (may be a debug build)",
					Message,
				);
			}
		}
	}

	Report.Info(
		"scan cap",
		`assets above 40 MiB are counted in the directory walk but not marker-scanned${OversizedSkipped ? ` (${OversizedSkipped} skipped)` : ""}`,
	);

	return Report;
}

const IsMain =
	Boolean(process.argv[1]) &&
	import.meta.url === pathToFileURL(process.argv[1]).href;

if (IsMain) {
	Main({
		Booleans: ["Production", "Require", "Update"],
		Name,
		Run,
		Usage: "Usage: node Script/Validate/CheckBundleDce.mjs [--Dir <path>] [--MaxTotalBytes <n>] [--MaxFileBytes <n>] [--Require] [--Production] [--Strict] [--Json]",
		Values: ["Dir", "MaxTotalBytes", "MaxFileBytes"],
	});
}
