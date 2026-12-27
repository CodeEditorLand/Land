#!/usr/bin/env node
/**
 * # Script/Validate/CheckFactDerivedKeys: parity and freshness for fact-derived key tables
 *
 * `Script/DeriveKeys.mjs` (derive-keys-from-facts) derives two Rust key tables
 * from parsed VS Code facts and authored routing arms instead of hand lists:
 *
 * - `Element/Mountain/Configuration/Generated/Fact/Keys.rs`
 *   (`ScmMethods::Const`, `LanguageFeatureChannels::Const`)
 * - `Element/Mountain/Configuration/Generated/Fact/Keys.certificate.json`
 *   `{ Generator, Schema, Inputs:[{Path,SHA256}], Outputs:[{Path,SHA256}], Counts }`
 *   (lower-case spellings are accepted too)
 *
 * This read-only validator recomputes the expected sets independently:
 *
 * 1. certificate input/output SHA-256 values match the files on disk;
 * 2. `ScmMethods` equals the sorted unique `$`-stripped method names of the
 *    `MainThreadSCM` and `MainThreadQuickDiff` channels in
 *    `Element/Rest/Generated/Fact/vscode-protocol.json`;
 * 3. `LanguageFeatureChannels` equals the `"language:*"` match arms of
 *    Mountain's `.../LanguageFeatures/Routing/Route.rs` in first-appearance
 *    order (bare or `language:`-prefixed spelling accepted);
 * 4. both arrays are duplicate-free; `ScmMethods` is sorted;
 * 5. the migrated consumers (`Passthrough/SCM_METHODS.rs`,
 *    `Routing/Channels.rs`) no longer carry a string-literal key array and
 *    reference `Generated_Fact_Keys` (warning until the migration lands).
 *
 * Skips cleanly (info) while the generator/certificate have not been written.
 *
 *   node Script/Validate/CheckFactDerivedKeys.mjs [--Strict] [--Json]
 */
import { join } from "node:path";
import { pathToFileURL } from "node:url";
import { CreateReport, Main } from "./lib/Harness.mjs";
import {
	IsFile,
	ReadJson,
	ReadText,
	RepoRoot,
	Sha256,
} from "./lib/Repository.mjs";

export const Name = "fact-keys";

const CertificateRelative =
	"Element/Mountain/Configuration/Generated/Fact/Keys.certificate.json";
const OutputRelative =
	"Element/Mountain/Configuration/Generated/Fact/Keys.rs";
const ProtocolRelative =
	"Element/Rest/Generated/Fact/vscode-protocol.json";
const RouteRelative =
	"Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/ExtensionManagement/LanguageFeatures/Routing/Route.rs";
const Consumers = [
	"Element/Mountain/Configuration/Source/RPC/Cocoon/CocoonService/Protocol/GenericRequest/Passthrough/SCM_METHODS.rs",
	"Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/ExtensionManagement/LanguageFeatures/Routing/Channels.rs",
];
const ProtocolChannels = ["MainThreadSCM", "MainThreadQuickDiff"];

/** Parse one `pub mod Name { … pub const Const:&[&str] = &[ … ]; }` table. */
function ExtractStringArray(Source, Name) {
	const ModuleAt = Source.indexOf(`pub mod ${Name}`);

	if (ModuleAt === -1) return null;

	// Module bodies are flat (a doc comment plus the const); bound the slice.
	const Slice = Source.slice(ModuleAt, ModuleAt + 20000);
	const Match = Slice.match(
		/pub const Const\s*:\s*&\[&str\]\s*=\s*&\[([\s\S]*?)\];/,
	);

	if (!Match) return null;

	return [...Match[1].matchAll(/"([^"]*)"/g)].map((Each) => Each[1]);
}

/** Read a field that the certificate may spell in lower or upper case. */
function Field(Object, Lower, Upper) {
	return Object?.[Lower] ?? Object?.[Upper];
}

/** Run the fact-derived key parity checks; returns a report. */
export function Run(Options = {}) {
	const Root = Options.Root ?? RepoRoot;
	const Report = CreateReport(Name);
	const CertificatePath = join(Root, CertificateRelative);
	const OutputPath = join(Root, OutputRelative);

	if (!IsFile(CertificatePath) && !IsFile(OutputPath)) {
		Report.Info(
			"fact-derived keys",
			`${CertificateRelative} not generated yet (derive-keys-from-facts); skipped`,
		);

		return Report;
	}

	if (!IsFile(CertificatePath)) {
		Report.Error(
			"fact-derived key certificate exists",
			`${CertificateRelative} is missing while ${OutputRelative} exists`,
		);

		return Report;
	}

	const Certificate = ReadJson(CertificatePath);

	if (!Certificate.Ok) {
		Report.Error("parse Keys.certificate.json", Certificate.Error);

		return Report;
	}

	const Cert = Certificate.Value;

	if (!IsFile(OutputPath)) {
		Report.Error(
			"fact-derived key output exists",
			`${OutputRelative} is missing while the certificate exists`,
		);

		return Report;
	}

	// ---- 1. Certificate hash freshness -------------------------------------

	const HashProblems = [];
	const CertificateInputs = Field(Cert, "inputs", "Inputs");
	const CertificateOutputs = Field(Cert, "outputs", "Outputs");
	const CertificateCounts = Field(Cert, "counts", "Counts") ?? {};

	for (const [Section, RawEntries] of [
		["inputs", CertificateInputs],
		["outputs", CertificateOutputs],
	]) {
		const Entries = Array.isArray(RawEntries) ? RawEntries : null;

		if (!Entries) {
			HashProblems.push(`certificate.${Section} must be an array`);
			continue;
		}

		if (Entries.length === 0) {
			HashProblems.push(`certificate.${Section} is empty`);
		}

		for (const Entry of Entries) {
			const Relative = Field(Entry, "path", "Path");
			const Digest = Field(Entry, "sha256", "SHA256");

			if (
				!Entry ||
				typeof Relative !== "string" ||
				typeof Digest !== "string"
			) {
				HashProblems.push(`${Section} entry malformed: ${JSON.stringify(Entry)}`);
				continue;
			}

			const Path = join(Root, Relative);

			if (!IsFile(Path)) {
				HashProblems.push(`${Section} ${Relative} does not exist`);
				continue;
			}

			const Actual = Sha256(Path);

			if (Actual !== Digest.toLowerCase()) {
				HashProblems.push(
					`${Section} ${Relative}: certificate ${Digest} != actual ${Actual} (regenerate with Script/DeriveKeys.mjs)`,
				);
			}
		}
	}

	if (HashProblems.length === 0) {
		Report.Pass(
			"Keys.certificate.json input/output SHA-256 values match the files on disk",
		);
	} else {
		for (const Problem of HashProblems) {
			Report.Error("fact-derived key certificate is stale", Problem);
		}
	}

	// ---- 2. Expected SCM methods from parsed VS Code facts -----------------

	const ProtocolParsed = ReadJson(join(Root, ProtocolRelative));
	const ExpectedScm = [];
	let ScmOk = false;

	if (!ProtocolParsed.Ok) {
		Report.Error("parse vscode-protocol.json", ProtocolParsed.Error);
	} else {
		const Channels = ProtocolParsed.Value?.protocol?.channels ?? {};
		let MissingChannel = false;

		for (const Channel of ProtocolChannels) {
			const Methods = Channels?.[Channel]?.methods;

			if (!Methods || typeof Methods !== "object") {
				Report.Error(
					"protocol fact channel exists",
					`protocol.channels.${Channel}.methods is missing`,
				);
				MissingChannel = true;
				continue;
			}

			for (const Method of Object.keys(Methods)) {
				ExpectedScm.push(Method.replace(/^\$+/, ""));
			}
		}

		ScmOk = !MissingChannel;
	}

	const UniqueScm = [...new Set(ExpectedScm)].sort();

	// ---- 3. Expected language channels from Route.rs match arms ------------

	let RawLanguage = [];

	if (!IsFile(join(Root, RouteRelative))) {
		Report.Error("read Route.rs", `${RouteRelative} is missing`);
	} else {
		const Route = ReadText(join(Root, RouteRelative));

		// First-appearance order, de-duplicated: the generator documents
		// LanguageFeatureChannels as "in first-appearance order".
		RawLanguage = [
			...new Set(
				[...Route.matchAll(/"language:([^"]+)"\s*(?:\||=>)/g)].map(
					(Each) => Each[1],
				),
			),
		];
	}

	const BareLanguage = RawLanguage;

	// ---- 4. Generated arrays equal the expected sets ------------------------

	const Output = ReadText(OutputPath);
	const ScmArray = ExtractStringArray(Output, "ScmMethods");
	const LanguageArray = ExtractStringArray(Output, "LanguageFeatureChannels");

	if (!ScmArray) {
		Report.Error(
			"Keys.rs exposes ScmMethods::Const",
			"ScmMethods::Const:&[&str] array not found",
		);
	} else {
		const Sorted = [...ScmArray].sort();
		const Duplicates = ScmArray.filter(
			(Each, Index) => ScmArray.indexOf(Each) !== Index,
		);
		const IsSorted = ScmArray.every(
			(Each, Index) => Index === 0 || ScmArray[Index - 1] <= Each,
		);

		Report.Check(
			"ScmMethods::Const has no duplicates and is sorted",
			Duplicates.length === 0 && IsSorted,
			`duplicates=[${Duplicates.join(", ")}] sorted=${IsSorted}`,
		);

		if (ScmOk) {
			const Missing = UniqueScm.filter((Each) => !ScmArray.includes(Each));
			const Extra = Sorted.filter((Each) => !UniqueScm.includes(Each));

			Report.Check(
				"ScmMethods::Const equals the sorted unique SCM/QuickDiff methods from vscode-protocol facts",
				Missing.length === 0 && Extra.length === 0,
				`missing=[${Missing.join(", ")}] extra=[${Extra.join(", ")}] (facts: ${UniqueScm.length}, generated: ${ScmArray.length})`,
			);
		}

		const Count = Number(CertificateCounts?.ScmMethods);

		Report.Check(
			"certificate Counts.ScmMethods equals the generated ScmMethods length",
			Count === ScmArray.length,
			`certificate=${CertificateCounts?.ScmMethods} generated=${ScmArray.length}`,
		);
	}

	if (!LanguageArray) {
		Report.Error(
			"Keys.rs exposes LanguageFeatureChannels::Const",
			"LanguageFeatureChannels::Const:&[&str] array not found",
		);
	} else {
		const Normalized = LanguageArray.map((Each) =>
			Each.replace(/^language:/, ""),
		);
		const Duplicates = Normalized.filter(
			(Each, Index) => Normalized.indexOf(Each) !== Index,
		);
		const InOrder = Normalized.every(
			(Each, Index) => Index === 0 || Normalized[Index - 1] !== Each,
		);

		Report.Check(
			"LanguageFeatureChannels::Const has no duplicates (first-appearance order)",
			Duplicates.length === 0 && InOrder,
			`duplicates=[${Duplicates.join(", ")}]`,
		);

		const Missing = BareLanguage.filter((Each) => !Normalized.includes(Each));
		const Extra = Normalized.filter((Each) => !BareLanguage.includes(Each));
		const OrderMatches =
			Missing.length === 0 &&
			Extra.length === 0 &&
			Normalized.join("\n") === BareLanguage.join("\n");

		Report.Check(
			"LanguageFeatureChannels::Const equals the language:* match arms of Route.rs in first-appearance order",
			OrderMatches,
			`missing=[${Missing.join(", ")}] extra=[${Extra.join(", ")}] orderMatches=${OrderMatches} (arms: ${BareLanguage.length}, generated: ${Normalized.length})`,
		);

		const Count = Number(CertificateCounts?.LanguageFeatureChannels);

		Report.Check(
			"certificate Counts.LanguageFeatureChannels equals the generated array length",
			Count === Normalized.length,
			`certificate=${CertificateCounts?.LanguageFeatureChannels} generated=${Normalized.length}`,
		);
	}

	// ---- 5. Consumers are thin re-exports (warning until migration lands) ---

	for (const Relative of Consumers) {
		const Path = join(Root, Relative);

		if (!IsFile(Path)) {
			Report.Warn("fact-key consumer missing", Relative);
			continue;
		}

		const Text = ReadText(Path);
		const Literal = Text.match(
			/const\s+Const\s*:\s*&\[&str\]\s*=\s*&\[([\s\S]*?)\];/,
		);
		const LiteralCount = Literal
			? [...Literal[1].matchAll(/"([^"]*)"/g)].length
			: 0;

		if (LiteralCount > 1) {
			Report.Warn(
				"consumer still carries a hand-maintained key array",
				`${Relative}: ${LiteralCount} string literal(s); replace with a re-export of crate::Generated_Fact_Keys (derive-keys-from-facts migration pending)`,
			);
		} else if (!/Generated_Fact_Keys/.test(Text)) {
			Report.Warn(
				"consumer does not reference Generated_Fact_Keys",
				Relative,
			);
		} else {
			Report.Pass(`${Relative} is a thin re-export of the generated key table`);
		}
	}

	Report.Info(
		"inventory",
		`ScmMethods ${UniqueScm.length} expected, LanguageFeatureChannels ${BareLanguage.length} expected`,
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
		Usage: "Usage: node Script/Validate/CheckFactDerivedKeys.mjs [--Strict] [--Json] [--Quiet]",
	});
}
