#!/usr/bin/env node
/**
 * # Script/Validate/CheckKnowledgeDceParity: independent parity for the knowledge-DCE plan
 *
 * The knowledge-driven DCE machine (knowledge-dce-machine) emits
 * `.config/land/generated/knowledge-dce/{Plan,Certificate,State}.json` from
 * parsed VS Code facts and the generated profile descriptors. Its own
 * `Script/CheckKnowledgeDce.mjs --Check` owns stage-key freshness and the
 * canonical PlanDigest; this validator independently re-derives the expected
 * sets from the authored sources and cross-checks the emitted artifacts:
 *
 * - every generated profile descriptor has a Plan entry, and Certificate
 *   Counts.Profiles / Counts.Capabilities / Counts.SharedDefines /
 *   Counts.DefinesPerProfile agree with the sources;
 * - every capability parsed from `Element/Wind/Source/Utility/Tier.ts`
 *   (type union + `Pick<…>("Cap", "Default")` row) has a Tiers decision in
 *   every profile/variant whose value is inside its allowed union;
 * - every Tiers key (including TierExtras such as `CommandEventBroadcast` and
 *   `Shim`) emits both `__LandTier_<Cap>__` and `import.meta.env.Tier<Cap>`
 *   define literals;
 * - every profile/variant Defines table carries all shared rows from
 *   `Build::Define::Table`; non-dynamic values are JSON/JS literals; null
 *   values are declared in DynamicDefines;
 * - every `ChannelRouteTier` prefix parsed from `ChannelRouteMap.ts` is in
 *   every RouteDispatch and its value is allowed for the mapped capability;
 * - Certificate Invariants are all Ok, PlanDigest equals the plan stage
 *   digest, Counts.Variants matches Plan.Variants, dead-branch and prune
 *   counts match the Plan, and non-glob Certificate.Inputs SHA-256 values
 *   match the files on disk (glob/directory digests are owned by
 *   `Script/CheckKnowledgeDce.mjs --Check`).
 *
 * Skips cleanly (info) when the machine artifacts are absent.
 *
 *   node Script/Validate/CheckKnowledgeDceParity.mjs [--Strict] [--Json]
 */
import { join } from "node:path";
import { pathToFileURL } from "node:url";
import { ExtractDescriptorEntries, ExtractRustDefineTable } from "./lib/Extract.mjs";
import { CreateReport, Main } from "./lib/Harness.mjs";
import {
	IsFile,
	ReadJson,
	ReadText,
	RepoRoot,
	Sample,
	Sha256,
} from "./lib/Repository.mjs";

export const Name = "knowledge-dce";

const BaseRelative = ".config/land/generated/knowledge-dce";
const TierRelative = "Element/Wind/Source/Utility/Tier.ts";
const RouteMapRelative = "Element/Wind/Source/IPC/ChannelRouteMap.ts";
const TableRelative =
	"Element/Common/Configuration/Source/Runtime/Build/Define/Table.rs";
const DescriptorsRelative = ".config/land/generated/Profile_Descriptors.rs";

/** Parse `export type Tier<Cap>Value = "A" | "B";` unions from Tier.ts. */
export function ParseTierUnions(Source) {
	const Unions = new Map();

	for (const Match of Source.matchAll(
		/export type Tier(\w+)Value\s*=\s*([^;]+);/g,
	)) {
		const Values = [...Match[2].matchAll(/"([^"]+)"/g)].map(
			(Each) => Each[1],
		);

		Unions.set(Match[1], new Set(Values));
	}

	return Unions;
}

/** Parse the `Pick<TierXValue>("X", "Default", …)` rows from Tier.ts. */
export function ParseTierDefaults(Source) {
	const Defaults = new Map();

	for (const Match of Source.matchAll(
		/^\s*(\w+)\s*:\s*Pick<\s*Tier(\w+)Value\s*>\s*\(\s*"([^"]+)"\s*,\s*"([^"]+)"/gm,
	)) {
		Defaults.set(Match[1], {
			Default: Match[4],
			Key: Match[3],
			TypeName: Match[2],
		});
	}

	return Defaults;
}

/** Parse `ChannelRouteTier` prefix → capability name from ChannelRouteMap.ts. */
export function ParseChannelRouteTier(Source) {
	const Match = Source.match(
		/export const ChannelRouteTier[^=]*=\s*\{([\s\S]*?)\};/,
	);

	if (!Match) return new Map();

	const Routes = new Map();

	for (const Row of Match[1].matchAll(/^\s*([A-Za-z0-9_]+)\s*:\s*"([^"]+)"/gm)) {
		Routes.set(Row[1], Row[2]);
	}

	return Routes;
}

function IsJsLiteral(Value) {
	if (typeof Value !== "string") return false;

	try {
		JSON.parse(Value);

		return true;
	} catch {
		return /^(?:true|false|null|undefined|-?\d+(?:\.\d+)?)$/.test(Value);
	}
}

/** Run the knowledge-DCE parity checks; returns a report. */
export function Run(Options = {}) {
	const Root = Options.Root ?? RepoRoot;
	const Report = CreateReport(Name);
	const Directory = join(Root, BaseRelative);
	const PlanPath = join(Directory, "Plan.json");
	const CertificatePath = join(Directory, "Certificate.json");

	if (!IsFile(PlanPath) && !IsFile(CertificatePath)) {
		Report.Info(
			"knowledge-DCE artifacts",
			`${BaseRelative}/{Plan,Certificate}.json not present yet; skipped`,
		);

		return Report;
	}

	if (!IsFile(PlanPath) || !IsFile(CertificatePath)) {
		Report.Error(
			"knowledge-DCE artifacts complete",
			`${BaseRelative}: Plan.json and Certificate.json must both exist`,
		);

		return Report;
	}

	const PlanParsed = ReadJson(PlanPath);
	const CertParsed = ReadJson(CertificatePath);

	if (!PlanParsed.Ok) {
		Report.Error("parse knowledge-dce/Plan.json", PlanParsed.Error);

		return Report;
	}

	if (!CertParsed.Ok) {
		Report.Error("parse knowledge-dce/Certificate.json", CertParsed.Error);

		return Report;
	}

	const Plan = PlanParsed.Value;
	const Cert = CertParsed.Value;
	const Profiles = Plan?.Profiles && typeof Plan.Profiles === "object" ? Plan.Profiles : {};
	const Variants = Plan?.Variants && typeof Plan.Variants === "object" ? Plan.Variants : {};
	const Counts = Cert?.Counts ?? {};

	// ---- Authored sources ---------------------------------------------------

	const TierSource = IsFile(join(Root, TierRelative)) ? ReadText(join(Root, TierRelative)) : "";
	const Unions = ParseTierUnions(TierSource);
	const Defaults = ParseTierDefaults(TierSource);
	const Routes = IsFile(join(Root, RouteMapRelative))
		? ParseChannelRouteTier(ReadText(join(Root, RouteMapRelative)))
		: new Map();
	const SharedDefines = IsFile(join(Root, TableRelative))
		? ExtractRustDefineTable(ReadText(join(Root, TableRelative))).map((Each) => Each.Define)
		: [];
	const DescriptorNames = IsFile(join(Root, DescriptorsRelative))
		? ExtractDescriptorEntries(ReadText(join(Root, DescriptorsRelative))).map(
				(Each) => Each.Name,
			)
		: [];

	Report.Check(
		"Tier.ts parsed into capability unions and Pick rows",
		Unions.size > 0 && Unions.size === Defaults.size,
		`unions=${Unions.size} picks=${Defaults.size}`,
	);

	for (const [Capability, Row] of Defaults) {
		const Allowed = Unions.get(Row.TypeName);

		if (!Allowed || Row.Key !== Capability) {
			Report.Error(
				"Tier.ts row identity",
				`${Capability}: Pick key '${Row.Key}' / type 'Tier${Row.TypeName}Value' does not match a union`,
			);
		} else if (!Allowed.has(Row.Default)) {
			Report.Error(
				"Tier.ts default is allowed",
				`${Capability}: default '${Row.Default}' not in [${[...Allowed].join(", ")}]`,
			);
		}
	}

	Report.Check(
		"ChannelRouteTier parsed from ChannelRouteMap.ts",
		Routes.size > 0,
		`${Routes.size} prefix(es)`,
	);

	// ---- Certificate invariants and digest ----------------------------------

	const Invariants = Array.isArray(Cert?.Invariants) ? Cert.Invariants : [];
	const FailedInvariants = Invariants.filter((Each) => Each?.Ok !== true);

	Report.Check(
		"every Certificate invariant is Ok",
		Invariants.length > 0 && FailedInvariants.length === 0,
		FailedInvariants.length
			? FailedInvariants.map((Each) => `${Each.Id}: ${Each.Detail}`).join(" | ")
			: `invariants=${Invariants.length}`,
	);

	Report.Check(
		"Plan.Version and Certificate.Version are knowledge-dce",
		String(Plan?.Version ?? "").startsWith("knowledge-dce") &&
			Plan?.Version === Cert?.Version,
		`plan='${Plan?.Version}' certificate='${Cert?.Version}'`,
	);

	const PlanStage = Array.isArray(Cert?.Stages)
		? Cert.Stages.find((Each) => Each?.Name === "plan")
		: null;

	Report.Check(
		"Certificate.PlanDigest equals the plan stage digest",
		Boolean(PlanStage) && PlanStage.Digest === Cert?.PlanDigest,
		`planDigest=${Cert?.PlanDigest} stage=${PlanStage?.Digest}`,
	);

	const PlanBytesDigest = Sha256(PlanPath);

	Report.Check(
		"Certificate.PlanDigest equals sha256 of Plan.json bytes",
		String(Cert?.PlanDigest ?? "").toLowerCase() === PlanBytesDigest,
		`certificate=${Cert?.PlanDigest} actual=${PlanBytesDigest}`,
	);

	const StatePath = join(Directory, "State.json");

	if (IsFile(StatePath)) {
		const StateParsed = ReadJson(StatePath);

		if (!StateParsed.Ok) {
			Report.Error("parse knowledge-dce/State.json", StateParsed.Error);
		} else {
			const State = StateParsed.Value;
			const StateProblems = [];

			if (State?.PlanDigest !== Cert?.PlanDigest) {
				StateProblems.push(`PlanDigest state=${State?.PlanDigest} certificate=${Cert?.PlanDigest}`);
			}

			const CertificateBytesDigest = Sha256(CertificatePath);

			if (String(State?.CertificateDigest ?? "").toLowerCase() !== CertificateBytesDigest) {
				StateProblems.push(
					`CertificateDigest state=${State?.CertificateDigest} actual=${CertificateBytesDigest}`,
				);
			}

			if (State?.Version !== Cert?.Version) {
				StateProblems.push(`Version state=${State?.Version} certificate=${Cert?.Version}`);
			}

			Report.Check(
				"State.json cache metadata agrees with Certificate.json and its file digests",
				StateProblems.length === 0,
				StateProblems.join("; "),
			);
		}
	} else {
		Report.Info("knowledge-dce/State.json", "not present; cache metadata check skipped");
	}

	// ---- Certificate input freshness (non-glob entries) ---------------------

	const Inputs = Cert?.Inputs && typeof Cert.Inputs === "object" ? Cert.Inputs : {};
	const StaleInputs = [];
	let DirectInputs = 0;
	let GlobInputs = 0;

	for (const [Relative, Digest] of Object.entries(Inputs)) {
		if (Relative.includes("*")) {
			GlobInputs++;
			continue;
		}

		DirectInputs++;
		const Path = join(Root, Relative);

		if (!IsFile(Path)) {
			StaleInputs.push(`${Relative}: missing`);
			continue;
		}

		const Actual = Sha256(Path);

		if (Actual !== String(Digest).toLowerCase()) {
			StaleInputs.push(`${Relative}: certificate ${Digest} != actual ${Actual}`);
		}
	}

	if (StaleInputs.length === 0) {
		Report.Pass(
			`${DirectInputs} direct Certificate.Inputs SHA-256 value(s) match the files on disk (${GlobInputs} glob digest(s) owned by CheckKnowledgeDce --Check)`,
		);
	} else {
		for (const Stale of StaleInputs) {
			Report.Error(
				"knowledge-DCE certificate input is stale",
				`${Stale}; run: node Script/CheckKnowledgeDce.mjs --Check`,
			);
		}
	}

	// ---- Profile coverage and counts ---------------------------------------

	const ProfileNames = Object.keys(Profiles);
	const MissingDescriptors = DescriptorNames.filter((Each) => !(Each in Profiles));
	const ExtraProfiles = ProfileNames.filter((Each) => !DescriptorNames.includes(Each));

	Report.Check(
		"Plan.Profiles covers every generated profile descriptor exactly",
		MissingDescriptors.length === 0 && ExtraProfiles.length === 0,
		`missing=[${Sample(MissingDescriptors)}] extra=[${Sample(ExtraProfiles)}]`,
	);

	const CountProblems = [];

	if (Number(Counts.Profiles) !== ProfileNames.length) {
		CountProblems.push(`Counts.Profiles=${Counts.Profiles} plan=${ProfileNames.length}`);
	}

	if (Number(Counts.Profiles) !== DescriptorNames.length) {
		CountProblems.push(`Counts.Profiles=${Counts.Profiles} descriptors=${DescriptorNames.length}`);
	}

	if (Number(Counts.Capabilities) !== Unions.size) {
		CountProblems.push(`Counts.Capabilities=${Counts.Capabilities} Tier.ts=${Unions.size}`);
	}

	if (Number(Counts.SharedDefines) !== SharedDefines.length) {
		CountProblems.push(`Counts.SharedDefines=${Counts.SharedDefines} Table.rs=${SharedDefines.length}`);
	}

	if (Object.keys(Variants).length !== Number(Counts.Variants)) {
		CountProblems.push(`Counts.Variants=${Counts.Variants} plan=${Object.keys(Variants).length}`);
	}

	Report.Check(
		"Certificate.Counts agree with the Plan and authored sources",
		CountProblems.length === 0,
		CountProblems.join("; "),
	);

	// ---- Per-decision validation (profiles and variants) --------------------

	const Findings = [];
	const Fail = (Where, Message) => {
		if (Findings.length < 400) Findings.push(`${Where}: ${Message}`);
	};
	const DeadBranchCounts = {};
	const VariantBranchCounts = {};
	const PruneTotal = { Count: 0 };
	const PruneIds = new Set();
	const DefineCounts = new Set();

	// Profiles carry the full Tiers/Defines/RouteDispatch decision. Variants
	// (plan v4) are sparse overlay deltas: ChangedTiers, a Defines delta and an
	// optional RouteDispatch delta, so coverage is required only for profiles.
	const ValidateDecision = (Kind, Name, Decision, Full) => {
		const Where = `${Kind}/${Name}`;

		if (!Decision || typeof Decision !== "object") {
			Fail(Where, "decision is not an object");
			return;
		}

		const Tiers = Decision.Tiers && typeof Decision.Tiers === "object" ? Decision.Tiers : {};
		const ChangedTiers =
			Decision.ChangedTiers && typeof Decision.ChangedTiers === "object"
				? Decision.ChangedTiers
				: {};
		const Defines = Decision.Defines && typeof Decision.Defines === "object" ? Decision.Defines : {};
		const Dynamic = new Set(Array.isArray(Decision.DynamicDefines) ? Decision.DynamicDefines : []);
		const RouteDispatch =
			Decision.RouteDispatch && typeof Decision.RouteDispatch === "object"
				? Decision.RouteDispatch
				: {};

		if (Full) DefineCounts.add(Object.keys(Defines).length);

		if (Full) {
			// Profiles: every Tier.ts capability has an allowed value.
			for (const [Capability, Allowed] of Unions) {
				if (!(Capability in Tiers)) {
					Fail(Where, `Tiers missing capability '${Capability}'`);
					continue;
				}

				const Value = Tiers[Capability];

				if (typeof Value !== "string" || !Allowed.has(Value)) {
					Fail(Where, `Tiers.${Capability}='${Value}' is not allowed [${[...Allowed].join(", ")}]`);
				}
			}

			// Every Tiers key (including TierExtras/Shim) emits both defines.
			for (const [Capability, Value] of Object.entries(Tiers)) {
				if (typeof Value !== "string" || Value.length === 0) {
					Fail(Where, `Tiers.${Capability} is not a non-empty string`);
				}

				for (const Key of [`__LandTier_${Capability}__`, `import.meta.env.Tier${Capability}`]) {
					if (!(Key in Defines)) {
						Fail(Where, `Defines missing '${Key}' for Tiers key '${Capability}'`);
					} else if (Defines[Key] !== JSON.stringify(Value)) {
						Fail(
							Where,
							`Defines['${Key}']=${JSON.stringify(Defines[Key])} != JSON.stringify(Tiers.${Capability})`,
						);
					}
				}
			}
		} else {
			// Variants: ChangedTiers deltas must stay inside the capability union.
			for (const [Capability, Value] of Object.entries(ChangedTiers)) {
				if (typeof Value !== "string" || Value.length === 0) {
					Fail(Where, `ChangedTiers.${Capability} is not a non-empty string`);
					continue;
				}

				const Allowed = Unions.get(Capability);

				if (Allowed && !Allowed.has(Value)) {
					Fail(
						Where,
						`ChangedTiers.${Capability}='${Value}' is not allowed [${[...Allowed].join(", ")}]`,
					);
				}
			}
		}

		// Shared define vocabulary (profiles only).
		if (Full) {
			for (const Define of SharedDefines) {
				if (!(Define in Defines)) {
					Fail(Where, `Defines missing shared row '${Define}'`);
				}
			}
		}

		// Literal values; null only for declared dynamic defines.
		for (const [Key, Value] of Object.entries(Defines)) {
			if (Value === null || Value === undefined) {
				if (!Dynamic.has(Key)) {
					Fail(Where, `Defines['${Key}'] is null but not listed in DynamicDefines`);
				}

				continue;
			}

			if (!Dynamic.has(Key) && !IsJsLiteral(Value)) {
				Fail(Where, `Defines['${Key}'] is not a JSON/JS literal: ${JSON.stringify(Value).slice(0, 80)}`);
			}
		}

		if (Full) {
			// Route dispatch covers every ChannelRouteTier prefix with an allowed value.
			for (const [Prefix, Capability] of Routes) {
				if (!(Prefix in RouteDispatch)) {
					Fail(Where, `RouteDispatch missing prefix '${Prefix}'`);
					continue;
				}

				const Allowed = Unions.get(Capability);

				if (Allowed && !Allowed.has(RouteDispatch[Prefix])) {
					Fail(
						Where,
						`RouteDispatch.${Prefix}='${RouteDispatch[Prefix]}' not allowed for ${Capability} [${[...Allowed].join(", ")}]`,
					);
				}
			}
		} else {
			// Variants: only the dispatched prefixes present in the delta are checked.
			for (const [Prefix, Value] of Object.entries(RouteDispatch)) {
				const Capability = Routes.get(Prefix);

				if (!Capability) continue;

				const Allowed = Unions.get(Capability);

				if (Allowed && !Allowed.has(Value)) {
					Fail(
						Where,
						`RouteDispatch.${Prefix}='${Value}' not allowed for ${Capability} [${[...Allowed].join(", ")}]`,
					);
				}
			}
		}

		for (const [Prefix, Value] of Object.entries(RouteDispatch)) {
			if (typeof Value !== "string" || Value.length === 0) {
				Fail(Where, `RouteDispatch.${Prefix} is not a non-empty string`);
			}
		}

		for (const Branch of Array.isArray(Decision.DeadBranches) ? Decision.DeadBranches : []) {
			if (!Branch?.Id) continue;

			if (Kind === "profile") {
				DeadBranchCounts[Branch.Id] = (DeadBranchCounts[Branch.Id] ?? 0) + 1;
			} else {
				VariantBranchCounts[Branch.Id] = (VariantBranchCounts[Branch.Id] ?? 0) + 1;
			}
		}

		if (Kind === "profile") {
			const Candidates = Array.isArray(Decision.PruneCandidates)
				? Decision.PruneCandidates
				: [];

			PruneTotal.Count += Candidates.length;

			for (const Candidate of Candidates) {
				const Id = typeof Candidate === "string" ? Candidate : Candidate?.id;

				if (typeof Id === "string") PruneIds.add(Id);
			}
		}
	};

	for (const [Name, Decision] of Object.entries(Profiles)) {
		ValidateDecision("profile", Name, Decision, true);
	}

	for (const [Name, Variant] of Object.entries(Variants)) {
		ValidateDecision("variant", Name, Variant, false);

		if (!(Variant?.Profile in Profiles)) {
			Fail(`variant/${Name}`, `Profile '${Variant?.Profile}' is not in Plan.Profiles`);
		}

		if (!(Variant?.Overlay in (Plan?.Overlays ?? {}))) {
			Fail(`variant/${Name}`, `Overlay '${Variant?.Overlay}' is not in Plan.Overlays`);
		}
	}

	if (Findings.length === 0) {
		Report.Pass(
			`all ${ProfileNames.length} profiles and ${Object.keys(Variants).length} variants carry allowed tiers, complete capability/shared defines and full route dispatch`,
		);
	} else {
		for (const Finding of Findings.slice(0, 60)) {
			Report.Error("knowledge-DCE decision parity", Finding);
		}

		if (Findings.length > 60) {
			Report.Error(
				"knowledge-DCE decision parity",
				`… +${Findings.length - 60} more finding(s)`,
			);
		}
	}

	// ---- Derived counts: defines per profile, dead branches, prune ---------

	const DefineCountProblems = [...DefineCounts].filter(
		(Each) => Each !== Number(Counts.DefinesPerProfile),
	);

	Report.Check(
		"every profile Defines table has Counts.DefinesPerProfile rows",
		DefineCountProblems.length === 0,
		`observed=[${[...DefineCounts].join(", ")}] Counts.DefinesPerProfile=${Counts.DefinesPerProfile}`,
	);

	const ExpectedDead = Counts.DeadBranchProfiles ?? {};
	const DeadProblems = [];

	for (const Id of new Set([...Object.keys(ExpectedDead), ...Object.keys(DeadBranchCounts)])) {
		if (Number(ExpectedDead[Id] ?? 0) !== (DeadBranchCounts[Id] ?? 0)) {
			DeadProblems.push(`${Id}: certificate=${ExpectedDead[Id] ?? 0} plan=${DeadBranchCounts[Id] ?? 0}`);
		}
	}

	Report.Check(
		"Certificate.Counts.DeadBranchProfiles equals the Plan dead-branch counts",
		DeadProblems.length === 0,
		DeadProblems.join("; "),
	);

	const ExpectedVariantDead = Counts.DeadBranchVariants ?? {};
	const VariantDeadProblems = [];

	for (const Id of new Set([
		...Object.keys(ExpectedVariantDead),
		...Object.keys(VariantBranchCounts),
	])) {
		if (
			Number(ExpectedVariantDead[Id] ?? 0) !== (VariantBranchCounts[Id] ?? 0)
		) {
			VariantDeadProblems.push(
				`${Id}: certificate=${ExpectedVariantDead[Id] ?? 0} plan=${VariantBranchCounts[Id] ?? 0}`,
			);
		}
	}

	Report.Check(
		"Certificate.Counts.DeadBranchVariants equals the Plan variant dead-branch counts",
		VariantDeadProblems.length === 0,
		VariantDeadProblems.join("; "),
	);

	const Services = Plan?.Services && typeof Plan.Services === "object" ? Plan.Services : {};
	const Unused = Array.isArray(Services.Unused) ? Services.Unused : [];
	const DisabledModules = Array.isArray(Services.DisabledModules)
		? Services.DisabledModules
		: [];
	const UnusedIds = new Set(
		Unused.map((Each) => (typeof Each === "string" ? Each : Each?.id)).filter(
			(Each) => typeof Each === "string",
		),
	);

	Report.Check(
		"Certificate.Counts.PruneCandidates equals Plan.Services.Unused length",
		Number(Counts.PruneCandidates ?? 0) === Unused.length,
		`certificate=${Counts.PruneCandidates} Services.Unused=${Unused.length}`,
	);

	Report.Check(
		"Certificate.Counts.DisabledModules equals Plan.Services.DisabledModules length",
		Number(Counts.DisabledModules ?? 0) === DisabledModules.length,
		`certificate=${Counts.DisabledModules} Services.DisabledModules=${DisabledModules.length}`,
	);

	const UnknownPrune = [...PruneIds].filter((Each) => !UnusedIds.has(Each));
	const UnreferencedUnused = [...UnusedIds].filter((Each) => !PruneIds.has(Each));

	Report.Check(
		"every profile PruneCandidates entry references a Services.Unused fact",
		UnknownPrune.length === 0,
		`unknown=[${Sample(UnknownPrune)}] (profile entries=${PruneTotal.Count}, distinct=${PruneIds.size}, Services.Unused=${UnusedIds.size}, not reachable from any profile=${UnreferencedUnused.length})`,
	);

	Report.Info(
		"inventory",
		`${ProfileNames.length} profiles, ${Object.keys(Variants).length} variants, ${Unions.size} Tier.ts capabilities, ${Routes.size} routed prefixes, ${SharedDefines.length} shared defines`,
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
		Usage: "Usage: node Script/Validate/CheckKnowledgeDceParity.mjs [--Strict] [--Json] [--Quiet]",
	});
}
