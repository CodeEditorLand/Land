#!/usr/bin/env node
/**
 * # Script/Validate/CheckGolden: byte-exact golden snapshot of generated artifacts
 *
 * Records SHA-256 + byte length for every file under `.config/land/generated`
 * (aliases, pairings, Profile_Descriptors.rs and the 96 profile TOMLs) in
 * `Script/Validate/Golden/GeneratedArtifacts.json`.
 *
 * The semantic cross-checks live in `CheckProfiles.mjs`; this golden catches
 * any byte-level drift in generated output (changed default, reordered key,
 * new profile) that a reviewer must acknowledge.
 *
 * Update mechanism (after an intentional generator/source change):
 *
 *   node Script/Validate/CheckGolden.mjs --Update
 *
 * then review `git diff -- Script/Validate/Golden/GeneratedArtifacts.json`.
 *
 *   node Script/Validate/CheckGolden.mjs [--Update] [--Json]
 */
import { statSync } from "node:fs";
import { join } from "node:path";
import { pathToFileURL } from "node:url";
import { CreateReport, Main } from "./lib/Harness.mjs";
import {
	DiffSets,
	IsFile,
	ReadJson,
	RelativeTo,
	RepoRoot,
	Sample,
	Sha256,
	WalkFiles,
	WriteJson,
} from "./lib/Repository.mjs";

export const Name = "golden";

/** Relative path of the golden snapshot inside the repository. */
export const GoldenRelative =
	"Script/Validate/Golden/GeneratedArtifacts.json";

/** Relative directory whose every file is snapshotted. */
export const ArtifactRelative = ".config/land/generated";

/**
 * Subtrees owned by another freshness mechanism. `knowledge-dce/` carries its
 * own Certificate/Plan digests validated by `Script/CheckKnowledgeDce.mjs`
 * (knowledge-dce-machine); snapshotting it here would double-own its update.
 */
const ExcludedPrefixes = [".config/land/generated/knowledge-dce/"];

/** Collect the current artifact digest map. */
export function CollectArtifacts(Root) {
	const Directory = join(Root, ArtifactRelative);
	const Artifacts = {};

	for (const File of WalkFiles(Directory, { IgnoreDirs: [] })) {
		const Relative = RelativeTo(Root, File);

		if (ExcludedPrefixes.some((Prefix) => Relative.startsWith(Prefix))) {
			continue;
		}

		Artifacts[Relative] = {
			bytes: statSync(File).size,
			sha256: Sha256(File),
		};
	}

	return Artifacts;
}

/** Run the golden snapshot check; returns a report. */
export function Run(Options = {}) {
	const Root = Options.Root ?? RepoRoot;
	const Report = CreateReport(Name);
	const GoldenPath = join(Root, GoldenRelative);
	const Artifacts = CollectArtifacts(Root);
	const Names = Object.keys(Artifacts).sort();

	if (Options.Update) {
		WriteJson(GoldenPath, {
			Artifacts,
			GeneratedBy: "node Script/Validate/CheckGolden.mjs --Update",
			Note: "SHA-256 of every file under .config/land/generated. Regenerate only after an intentional generator/source change and review the diff.",
			Schema: 1,
		});
		Report.Info("golden updated", `${Names.length} artifact(s) -> ${GoldenRelative}`);

		return Report;
	}

	if (!IsFile(GoldenPath)) {
		Report.Error(
			"golden snapshot exists",
			`${GoldenRelative} is missing; run: node Script/Validate/CheckGolden.mjs --Update`,
		);

		return Report;
	}

	const Parsed = ReadJson(GoldenPath);

	if (!Parsed.Ok) {
		Report.Error("parse golden snapshot", Parsed.Error);

		return Report;
	}

	const Expected = Parsed.Value?.Artifacts ?? {};
	const ExpectedNames = Object.keys(Expected).sort();
	const Diff = DiffSets(ExpectedNames, Names);

	Report.Check(
		"generated artifact set matches the golden snapshot",
		Diff.Missing.length === 0 && Diff.Extra.length === 0,
		`missing=[${Sample(Diff.Missing)}] extra=[${Sample(Diff.Extra)}]`,
	);

	const Changed = [];

	for (const Relative of ExpectedNames) {
		if (!Artifacts[Relative]) continue;

		if (Artifacts[Relative].sha256 !== Expected[Relative].sha256) {
			Changed.push(Relative);
		}
	}

	if (Changed.length === 0) {
		Report.Pass(
			`all ${Names.length} generated artifacts match their golden SHA-256`,
		);
	} else {
		for (const Relative of Changed.slice(0, 40)) {
			Report.Error(
				"generated artifact drifted from golden",
				`${Relative}: expected ${Expected[Relative].sha256}, found ${Artifacts[Relative].sha256}`,
			);
		}

		if (Changed.length > 40) {
			Report.Error("generated artifact drift", `… +${Changed.length - 40} more`);
		}

		Report.Info(
			"update mechanism",
			"after an intentional regeneration run: node Script/Validate/CheckGolden.mjs --Update",
		);
	}

	Report.Info(
		"inventory",
		`${Names.length} artifact(s) tracked in ${GoldenRelative}`,
	);

	return Report;
}

const IsMain =
	Boolean(process.argv[1]) &&
	import.meta.url === pathToFileURL(process.argv[1]).href;

if (IsMain) {
	Main({
		Booleans: ["Update"],
		Name,
		Run,
		Usage: "Usage: node Script/Validate/CheckGolden.mjs [--Update] [--Strict] [--Json]",
	});
}
