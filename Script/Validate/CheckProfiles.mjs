#!/usr/bin/env node
/**
 * # Script/Validate/CheckProfiles: generated profile family consistency
 *
 * Cross-checks the authored `.config/land/profiles.toml` pairs against every
 * generated artifact derived from them:
 *
 * - `.config/land/generated/profiles/<name>.toml` (`[build].profile`, `[env]`)
 * - `.config/land/generated/pairings.toml`
 * - `.config/land/generated/aliases.toml` (`land-<name>` / `land-check-<name>`)
 * - `.config/land/generated/Profile_Descriptors.rs`
 * - `Element/Mountain/Configuration/Source/Route/Table/Presets.rs` (23 presets)
 * - `Element/Maintain/Configuration/Source/Icon/Variant.rs` (icon keys/art)
 *
 * This is the external, read-only counterpart to Maintain's
 * `Gate::Check::Surface::Profile_Matrix_Check` (which checks buildability from
 * the Rust side); it catches drift between the generated artifacts without a
 * build. Run from anywhere:
 *
 *   node Script/Validate/CheckProfiles.mjs
 *   node Script/Validate/CheckProfiles.mjs --Strict --Json
 */
import { readdirSync } from "node:fs";
import { join } from "node:path";
import { pathToFileURL } from "node:url";
import {
	DeriveIcon,
	ExtractDescriptorEntries,
	ExtractIconKeys,
	ExtractPresetRows,
	ParseAlias,
	SplitCsv,
} from "./lib/Extract.mjs";
import { CreateReport, Main } from "./lib/Harness.mjs";
import {
	DiffSets,
	IsFile,
	ReadText,
	RepoRoot,
} from "./lib/Repository.mjs";
import { ParseToml } from "./lib/Toml.mjs";

export const Name = "profiles";

/** Run the profile consistency checks; returns a report. */
export function Run(Options = {}) {
	const Root = Options.Root ?? RepoRoot;
	const Report = CreateReport(Name);
	const Generated = join(Root, ".config/land/generated");

	const ReadToml = (Label, Path) => {
		if (!IsFile(Path)) {
			Report.Error(`read ${Label}`, `${Path} is missing`);

			return null;
		}

		try {
			return ParseToml(ReadText(Path), Label);
		} catch (Cause) {
			Report.Error(`parse ${Label}`, Cause.message);

			return null;
		}
	};

	const ReadSource = (Label, Path) => {
		if (!IsFile(Path)) {
			Report.Error(`read ${Label}`, `${Path} is missing`);

			return null;
		}

		return ReadText(Path);
	};

	const Source = ReadToml(
		".config/land/profiles.toml",
		join(Root, ".config/land/profiles.toml"),
	);
	const Pairings = ReadToml(
		"generated/pairings.toml",
		join(Generated, "pairings.toml"),
	);
	const Aliases = ReadToml(
		"generated/aliases.toml",
		join(Generated, "aliases.toml"),
	);
	const DescriptorSource = ReadSource(
		"generated/Profile_Descriptors.rs",
		join(Generated, "Profile_Descriptors.rs"),
	);
	const PresetSource = ReadSource(
		"Route/Table/Presets.rs",
		join(
			Root,
			"Element/Mountain/Configuration/Source/Route/Table/Presets.rs",
		),
	);
	const VariantSource = ReadSource(
		"Icon/Variant.rs",
		join(Root, "Element/Maintain/Configuration/Source/Icon/Variant.rs"),
	);
	const RootCargo = ReadToml(
		"Cargo.toml",
		join(Root, "Cargo.toml"),
	);

	const Pairs =
		Source && Source.pair && typeof Source.pair === "object"
			? Source.pair
			: {};
	const PairNames = Object.keys(Pairs).sort();
	const Expected = PairNames.flatMap((Each) => [
		Each,
		`${Each}-reactor`,
	]).sort();

	const ProfilesDirectory = join(Generated, "profiles");
	let ProfileFiles = [];

	try {
		ProfileFiles = readdirSync(ProfilesDirectory)
			.filter((Each) => Each.endsWith(".toml"))
			.sort();
	} catch (Cause) {
		Report.Error("list generated profiles", Cause.message);
	}

	const ProfileNames = ProfileFiles.map((Each) => Each.slice(0, -5));
	const ProfileTexts = new Map();

	for (const File of ProfileFiles) {
		const Name = File.slice(0, -5);
		const Text = ReadText(join(ProfilesDirectory, File));

		try {
			ProfileTexts.set(Name, {
				Parsed: ParseToml(Text, `profiles/${File}`),
				Text,
			});
		} catch (Cause) {
			Report.Error(`parse profiles/${File}`, Cause.message);
		}
	}

	const PairingRows =
		Pairings && Pairings.pair && typeof Pairings.pair === "object"
			? Pairings.pair
			: {};
	const AliasRows =
		Aliases && Aliases.alias && typeof Aliases.alias === "object"
			? Aliases.alias
			: {};

	// ---- 1. Coverage: exactly the base + -reactor names exist everywhere ----

	const ProfileDiff = DiffSets(Expected, ProfileNames);

	Report.Check(
		"profiles directory has exactly one file per source pair (base + -reactor)",
		ProfileDiff.Missing.length === 0 && ProfileDiff.Extra.length === 0,
		`missing=[${ProfileDiff.Missing.join(", ")}] extra=[${ProfileDiff.Extra.join(", ")}]`,
	);

	const PairingDiff = DiffSets(Expected, Object.keys(PairingRows));

	Report.Check(
		"pairings.toml has exactly one [pair] per generated profile",
		PairingDiff.Missing.length === 0 && PairingDiff.Extra.length === 0,
		`missing=[${PairingDiff.Missing.join(", ")}] extra=[${PairingDiff.Extra.join(", ")}]`,
	);

	const ExpectedAliases = Expected.flatMap((Each) => [
		`land-${Each}`,
		`land-check-${Each}`,
	]);
	const AliasDiff = DiffSets(ExpectedAliases, Object.keys(AliasRows));

	Report.Check(
		"aliases.toml has land-<name> build and land-check-<name> check for every profile",
		AliasDiff.Missing.length === 0 && AliasDiff.Extra.length === 0,
		`missing=[${AliasDiff.Missing.join(", ")}] extra=[${AliasDiff.Extra.join(", ")}]`,
	);

	// ---- 2. Descriptors, presets, icons ----

	const Descriptors = DescriptorSource
		? ExtractDescriptorEntries(DescriptorSource)
		: [];
	const DescriptorMap = new Map();
	const DuplicateDescriptors = [];

	for (const Descriptor of Descriptors) {
		if (DescriptorMap.has(Descriptor.Name)) {
			DuplicateDescriptors.push(Descriptor.Name);
		}

		DescriptorMap.set(Descriptor.Name, Descriptor);
	}

	const DescriptorDiff = DiffSets(Expected, [...DescriptorMap.keys()]);

	Report.Check(
		"Profile_Descriptors.rs has exactly one descriptor per generated profile",
		DescriptorDiff.Missing.length === 0 &&
			DescriptorDiff.Extra.length === 0 &&
			DuplicateDescriptors.length === 0,
		`missing=[${DescriptorDiff.Missing.join(", ")}] extra=[${DescriptorDiff.Extra.join(", ")}] duplicates=[${DuplicateDescriptors.join(", ")}]`,
	);

	const Presets = PresetSource ? ExtractPresetRows(PresetSource) : new Map();
	const IconKeys = VariantSource ? ExtractIconKeys(VariantSource) : new Set();
	const CargoProfiles = new Set(
		RootCargo && RootCargo.profile && typeof RootCargo.profile === "object"
			? Object.keys(RootCargo.profile)
			: [],
	);

	Report.Check(
		"Presets.rs exposes the 23 named route presets",
		Presets.size === 23,
		`found ${Presets.size}`,
	);
	Report.Check(
		"Icon/Variant.rs exposes the stable icon keys",
		["bundled", "default", "embedded", "full", "nodefirst", "reactor", "rustonly"].every(
			(Key) => IconKeys.has(Key),
		),
		`found [${[...IconKeys].sort().join(", ")}]`,
	);

	// ---- 3. Per-profile agreement ----

	const Findings = [];
	const Fail = (Profile, Message) => {
		Findings.push(`${Profile}: ${Message}`);
	};
	const IconArt = new Map();

	for (const Profile of Expected) {
		const Base = Profile.replace(/-reactor$/, "");
		const Reactor = Profile.endsWith("-reactor");
		const SourceRow = Pairs[Base];
		const Pair = PairingRows[Profile];
		const Entry = ProfileTexts.get(Profile);
		const Descriptor = DescriptorMap.get(Profile);

		if (!SourceRow) {
			Fail(Profile, `no [pair.${Base}] in .config/land/profiles.toml`);
		}

		if (!Pair) Fail(Profile, "missing [pair] entry in pairings.toml");

		if (!Entry) Fail(Profile, "missing generated profile file");

		if (!Descriptor) Fail(Profile, "missing descriptor entry");

		if (!Pair || !Entry || !Descriptor) continue;

		const Env =
			Entry.Parsed && Entry.Parsed.env && typeof Entry.Parsed.env === "object"
				? Entry.Parsed.env
				: {};
		const BuildProfile = Entry.Parsed?.build?.profile;
		const ExpectedConfig = `.config/land/generated/profiles/${Profile}.toml`;
		const Features = SplitCsv(Pair.features);

		// Generated header marker.
		const FirstLine = Entry.Text.split(/\r?\n/, 1)[0] ?? "";

		if (
			!FirstLine.includes("Generated by Maintain Template") ||
			!/do not edit/i.test(FirstLine)
		) {
			Fail(Profile, `profile file lacks the generated header marker: ${FirstLine}`);
		}

		// Cargo profile agreement across source, pairings, profile, descriptor.
		if (SourceRow && Pair.cargo_profile !== SourceRow.cargo_profile) {
			Fail(
				Profile,
				`pairings cargo_profile '${Pair.cargo_profile}' != source '${SourceRow.cargo_profile}'`,
			);
		}

		if (BuildProfile !== Pair.cargo_profile) {
			Fail(
				Profile,
				`[build].profile '${BuildProfile}' != pairings cargo_profile '${Pair.cargo_profile}'`,
			);
		}

		if (Descriptor.Cargo_Profile !== Pair.cargo_profile) {
			Fail(
				Profile,
				`descriptor Cargo_Profile '${Descriptor.Cargo_Profile}' != pairings '${Pair.cargo_profile}'`,
			);
		}

		if (!CargoProfiles.has(Pair.cargo_profile)) {
			Fail(
				Profile,
				`cargo profile '${Pair.cargo_profile}' is not declared in root Cargo.toml [profile.*]`,
			);
		}

		// Pairing identity fields.
		if (Pair.config !== ExpectedConfig) {
			Fail(Profile, `pairings config '${Pair.config}' != '${ExpectedConfig}'`);
		}

		if (Pair.alias !== `land-${Profile}`) {
			Fail(Profile, `pairings alias '${Pair.alias}' != 'land-${Profile}'`);
		}

		if (Pair.check_alias !== `land-check-${Profile}`) {
			Fail(
				Profile,
				`pairings check_alias '${Pair.check_alias}' != 'land-check-${Profile}'`,
			);
		}

		// Aliases: exact command shape and feature parity.
		const BuildAliasRaw = AliasRows[`land-${Profile}`];
		const CheckAliasRaw = AliasRows[`land-check-${Profile}`];

		if (typeof BuildAliasRaw !== "string") {
			Fail(Profile, `missing alias land-${Profile}`);
		} else {
			const Alias = ParseAlias(BuildAliasRaw);

			if (!Alias) {
				Fail(Profile, `malformed alias land-${Profile}: ${BuildAliasRaw}`);
			} else {
				if (Alias.verb !== "build") {
					Fail(Profile, `alias land-${Profile} verb '${Alias.verb}' != build`);
				}

				if (Alias.config !== ExpectedConfig) {
					Fail(
						Profile,
						`alias land-${Profile} config '${Alias.config}' != '${ExpectedConfig}'`,
					);
				}

				if (Alias.features.join(",") !== Features.join(",")) {
					Fail(
						Profile,
						`alias land-${Profile} features [${Alias.features.join(",")}] != pairings [${Features.join(",")}]`,
					);
				}
			}
		}

		if (typeof CheckAliasRaw !== "string") {
			Fail(Profile, `missing alias land-check-${Profile}`);
		} else {
			const Alias = ParseAlias(CheckAliasRaw);

			if (!Alias) {
				Fail(
					Profile,
					`malformed alias land-check-${Profile}: ${CheckAliasRaw}`,
				);
			} else {
				if (Alias.verb !== "check") {
					Fail(
						Profile,
						`alias land-check-${Profile} verb '${Alias.verb}' != check`,
					);
				}

				if (Alias.config !== ExpectedConfig) {
					Fail(
						Profile,
						`alias land-check-${Profile} config '${Alias.config}' != '${ExpectedConfig}'`,
					);
				}

				if (Alias.features.join(",") !== Features.join(",")) {
					Fail(
						Profile,
						`alias land-check-${Profile} features [${Alias.features.join(",")}] != pairings [${Features.join(",")}]`,
					);
				}
			}
		}

		// Pairings vs generated [env] and descriptor.
		if (Pair.preset !== Env.LandPreset) {
			Fail(
				Profile,
				`pairings preset '${Pair.preset}' != env LandPreset '${Env.LandPreset}'`,
			);
		}

		if (Pair.variant !== Env.Variant) {
			Fail(
				Profile,
				`pairings variant '${Pair.variant}' != env Variant '${Env.Variant}'`,
			);
		}

		if (Descriptor.Preset !== Pair.preset) {
			Fail(
				Profile,
				`descriptor Preset '${Descriptor.Preset}' != pairings '${Pair.preset}'`,
			);
		}

		if (Descriptor.Variant !== Pair.variant) {
			Fail(
				Profile,
				`descriptor Variant '${Descriptor.Variant}' != pairings '${Pair.variant}'`,
			);
		}

		// Descriptor fields sourced from the generated environment.
		const EnvFields = [
			["LandRoute", Env.LandRoute],
			["Pack", Env.Pack],
			["Product", Env.Product],
			["Flavor", Env.ProductFlavor],
		];

		for (const [Field, Value] of EnvFields) {
			if (Descriptor[Field] !== Value) {
				Fail(
					Profile,
					`descriptor ${Field} '${Descriptor[Field]}' != env '${Value}'`,
				);
			}
		}

		if (Descriptor.Boot !== (Env.Boot === "true")) {
			Fail(
				Profile,
				`descriptor Boot ${Descriptor.Boot} != env Boot '${Env.Boot}'`,
			);
		}

		// Preset-derived descriptor fields.
		const Row = Presets.get(Pair.preset);

		if (!Row) {
			Fail(Profile, `preset '${Pair.preset}' is not in Presets.rs`);
		} else {
			const PresetFields = [
				["Shell", Row.shell],
				["Workbench", Row.workbench],
				["ExtensionHost", Row.extensionHost],
				["Transport", Row.transport],
				["Preset_Compile", Row.presetCompile],
			];

			for (const [Field, Value] of PresetFields) {
				if (Descriptor[Field] !== Value) {
					Fail(
						Profile,
						`descriptor ${Field} '${Descriptor[Field]}' != preset ${Pair.preset} '${Value}'`,
					);
				}
			}
		}

		// Reactor identity and feature derivation.
		if (Descriptor.Base !== Base) {
			Fail(Profile, `descriptor Base '${Descriptor.Base}' != '${Base}'`);
		}

		if (Descriptor.Reactor !== Reactor) {
			Fail(
				Profile,
				`descriptor Reactor ${Descriptor.Reactor} != name suffix ${Reactor}`,
			);
		}

		if (Reactor && Features[0] !== "ReactorBackend") {
			Fail(
				Profile,
				`-reactor features must start with ReactorBackend, found [${Features.join(",")}]`,
			);
		}

		if (!Reactor && Features.includes("ReactorBackend")) {
			Fail(Profile, "base profile must not enable ReactorBackend");
		}

		if (Descriptor.Features.join(",") !== Features.join(",")) {
			Fail(
				Profile,
				`descriptor Features [${Descriptor.Features.join(",")}] != pairings [${Features.join(",")}]`,
			);
		}

		const RouteFeatures = Features.filter(
			(Each) => Each !== "ReactorBackend" && Each !== "DevLog",
		);
		const DevLog = Features.includes("DevLog");
		const ExpectedFeatures = [
			...(Reactor ? ["ReactorBackend"] : []),
			...RouteFeatures,
			...(DevLog ? ["DevLog"] : []),
		];

		if (Descriptor.Route_Features.join(",") !== RouteFeatures.join(",")) {
			Fail(
				Profile,
				`descriptor Route_Features [${Descriptor.Route_Features.join(",")}] != [${RouteFeatures.join(",")}]`,
			);
		}

		if (Descriptor.DevLog !== DevLog) {
			Fail(
				Profile,
				`descriptor DevLog ${Descriptor.DevLog} != features DevLog ${DevLog}`,
			);
		}

		if (Descriptor.Features.join(",") !== ExpectedFeatures.join(",")) {
			Fail(
				Profile,
				`descriptor Features [${Descriptor.Features.join(",")}] != derived [${ExpectedFeatures.join(",")}]`,
			);
		}

		// [env] publishing rules: only -reactor variations publish overrides.
		if (Reactor) {
			if (SplitCsv(Env.CargoFeatures).join(",") !== Features.join(",")) {
				Fail(
					Profile,
					`env CargoFeatures '${Env.CargoFeatures}' != pairings features [${Features.join(",")}]`,
				);
			}

			if (Env.IconVariant !== "reactor") {
				Fail(
					Profile,
					`-reactor env IconVariant '${Env.IconVariant}' != 'reactor'`,
				);
			}
		} else {
			if (Env.CargoFeatures !== undefined) {
				Fail(Profile, "base profile must not publish env CargoFeatures");
			}

			if (Env.IconVariant !== undefined) {
				Fail(Profile, "base profile must not publish env IconVariant");
			}
		}

		// Icon variant identity and authored art.
		const ExpectedIcon = DeriveIcon(Env, IconKeys);

		if (Descriptor.Icon !== ExpectedIcon) {
			Fail(
				Profile,
				`descriptor Icon '${Descriptor.Icon}' != derived '${ExpectedIcon}'`,
			);
		}

		if (!IconKeys.has(String(Descriptor.Icon ?? "").toLowerCase())) {
			Fail(
				Profile,
				`descriptor Icon '${Descriptor.Icon}' is not a known icon variant key`,
			);
		}

		const Art =
			Descriptor.Icon === "reactor"
				? "app-icon-reactor.svg"
				: "app-icon.svg";

		IconArt.set(Art, IsFile(join(Root, "Element/Mountain", Art)));
	}

	// Generated headers of the table files.
	for (const [Label, Text] of [
		["aliases.toml", Aliases ? ReadText(join(Generated, "aliases.toml")) : ""],
		["pairings.toml", Pairings ? ReadText(join(Generated, "pairings.toml")) : ""],
		["Profile_Descriptors.rs", DescriptorSource ?? ""],
	]) {
		const FirstLine = Text.split(/\r?\n/, 1)[0] ?? "";

		Report.Check(
			`${Label} carries the generated header marker`,
			FirstLine.includes("Generated by Maintain Template") &&
				/do not edit/i.test(FirstLine),
			FirstLine,
		);
	}

	for (const [Art, Present] of IconArt) {
		Report.Check(`authored icon art Element/Mountain/${Art} exists`, Present);
	}

	Report.Info(
		"inventory",
		`${PairNames.length} source pairs -> ${Expected.length} profiles; ${Presets.size} presets; ${IconKeys.size} icon keys`,
	);

	if (Findings.length === 0) {
		Report.Pass(
			"every generated profile agrees with its source pair, aliases, pairings, preset and descriptor",
		);
	} else {
		for (const Finding of Findings.slice(0, 80)) {
			Report.Error("profile consistency", Finding);
		}

		if (Findings.length > 80) {
			Report.Error(
				"profile consistency",
				`… +${Findings.length - 80} more finding(s)`,
			);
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
		Usage: "Usage: node Script/Validate/CheckProfiles.mjs [--Strict] [--Json] [--Quiet]",
	});
}
