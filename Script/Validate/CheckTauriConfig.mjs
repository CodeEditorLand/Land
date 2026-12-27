#!/usr/bin/env node
/**
 * # Script/Validate/CheckTauriConfig: Tauri config, feature and plugin wiring
 *
 * Read-only static validation for the parts of the Tauri stack NOT covered by
 * `Script/VerifyTauriSurface.mjs` (owned by generated-ipc-assets, which
 * validates permissions/capabilities/CSP/command ACLs/MIME rows):
 *
 * 1. `Element/Mountain/tauri.conf*.json` parse; icons, license, entitlements
 *    and external binaries exist; build features are declared; the production
 *    frontendDist is reported when not built yet.
 * 2. Feature wiring: every `tauri` feature enabled in
 *    `Element/Mountain/Cargo.toml` exists in the vendored tauri manifest;
 *    `default-features = false`; `custom-protocol`, `wry`, `tray-icon`,
 *    `image-png`, `common-controls-v6` stay enabled; release-DCE candidates
 *    (`devtools`, `rustls-tls`, `dynamic-acl`, …) are reported as warnings;
 *    every `tauri/<feature>` reference resolves.
 * 3. Plugin wiring: every `tauri-plugin-*` crate referenced in Mountain source
 *    is declared; every declared plugin is referenced (warning).
 * 4. Root `[patch.crates-io]` tauri paths exist.
 *
 * Default mode fails on hard errors and reports tracked DCE debt as warnings
 * (`--Strict` makes warnings fail). Nothing is written.
 *
 *   node Script/Validate/CheckTauriConfig.mjs [--Strict] [--Json]
 */
import { readdirSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { FeatureTable } from "./lib/Extract.mjs";
import { CreateReport, Main } from "./lib/Harness.mjs";
import {
	Exists,
	IsDirectory,
	IsFile,
	ReadJson,
	ReadText,
	RepoRoot,
	WalkFiles,
} from "./lib/Repository.mjs";
import { ParseToml } from "./lib/Toml.mjs";

export const Name = "tauri-config";

/** Features that must remain enabled in every Mountain build. */
const RequiredTauriFeatures = [
	"common-controls-v6",
	"custom-protocol",
	"image-png",
	"tray-icon",
	"wry",
];

/** Features that pull unused runtime weight into product builds. */
const ForbiddenInProduct = [
	"config-json5",
	"config-toml",
	"devtools",
	"dynamic-acl",
	"isolation",
	"protocol-asset",
	"rustls-tls",
];

/** Run the Tauri configuration checks; returns a report. */
export function Run(Options = {}) {
	const Root = Options.Root ?? RepoRoot;
	const Report = CreateReport(Name);
	const Mountain = join(Root, "Element/Mountain");
	const TauriCrate = join(
		Root,
		"Dependency/Tauri/Dependency/Tauri/crates/tauri",
	);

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

	// ---- 1. Mountain manifest and vendored Tauri features ----------------

	const MountainManifest = ReadToml(
		"Element/Mountain/Cargo.toml",
		join(Mountain, "Cargo.toml"),
	);
	const MountainFeatures = FeatureTable(MountainManifest ?? {});
	const Dependencies =
		MountainManifest?.dependencies &&
		typeof MountainManifest.dependencies === "object"
			? MountainManifest.dependencies
			: {};
	const TauriDep =
		Dependencies.tauri && typeof Dependencies.tauri === "object"
			? Dependencies.tauri
			: {};
	const EnabledTauriFeatures = Array.isArray(TauriDep.features)
		? TauriDep.features.filter((Each) => typeof Each === "string")
		: [];

	const VendoredManifest = ReadToml(
		"Dependency/Tauri/.../crates/tauri/Cargo.toml",
		join(TauriCrate, "Cargo.toml"),
	);
	const VendoredFeatures = FeatureTable(VendoredManifest ?? {});

	if (VendoredFeatures.size > 0) {
		const Unknown = EnabledTauriFeatures.filter(
			(Feature) => !VendoredFeatures.has(Feature),
		);

		Report.Check(
			"every tauri feature enabled in Element/Mountain/Cargo.toml exists in vendored tauri",
			Unknown.length === 0,
			Unknown.length ? `unknown: ${Unknown.join(", ")}` : "",
		);

		const MissingRequired = RequiredTauriFeatures.filter(
			(Feature) => !EnabledTauriFeatures.includes(Feature),
		);

		Report.Check(
			"required Tauri features stay enabled (custom-protocol, wry, tray-icon, image-png, common-controls-v6)",
			MissingRequired.length === 0,
			MissingRequired.length
				? `missing: ${MissingRequired.join(", ")}`
				: "",
		);

		const Forbidden = EnabledTauriFeatures.filter((Feature) =>
			ForbiddenInProduct.includes(Feature),
		);

		if (Forbidden.length === 0) {
			Report.Pass(
				"no release-DCE-forbidden tauri features are enabled",
			);
		} else {
			for (const Feature of Forbidden) {
				Report.Warn(
					"tauri feature DCE",
					`'${Feature}' is enabled on Mountain's tauri dependency; product builds should not carry it (tauri-dce-integration owns removal)`,
				);
			}
		}

		// `tauri/<feature>` references in Mountain's own feature table.
		for (const [FeatureName, Items] of MountainFeatures) {
			for (const Item of Items) {
				if (!Item.startsWith("tauri/")) continue;

				const Target = Item.slice("tauri/".length);

				if (!VendoredFeatures.has(Target)) {
					Report.Error(
						"Mountain feature references unknown tauri feature",
						`${FeatureName} -> ${Item}`,
					);
				}
			}
		}
	} else {
		Report.Warn(
			"vendored tauri manifest",
			`${join(TauriCrate, "Cargo.toml")} missing or has no [features]; feature checks skipped`,
		);
	}

	Report.Check(
		"Mountain's tauri dependency disables default features (keeps dynamic-acl out)",
		TauriDep["default-features"] === false,
		`default-features=${String(TauriDep["default-features"])}`,
	);

	// Plugin crates: declared vs used in Mountain source.
	const DeclaredPlugins = Object.keys(Dependencies).filter((Key) =>
		Key.startsWith("tauri-plugin-"),
	);
	const UsedPlugins = new Set();

	for (const File of WalkFiles(join(Mountain, "Configuration/Source"), {
		Extensions: [".rs"],
		IgnoreDirs: ["Target", "node_modules", "Generated", "Test"],
	})) {
		const Text = ReadText(File);

		for (const Match of Text.matchAll(/tauri_plugin_([a-z0-9_]+)::/g)) {
			UsedPlugins.add(`tauri-plugin-${Match[1].replaceAll("_", "-")}`);
		}
	}

	for (const Plugin of UsedPlugins) {
		if (!DeclaredPlugins.includes(Plugin)) {
			Report.Error(
				"plugin used in Mountain source is not declared",
				`${Plugin} is referenced via tauri_plugin_*:: but absent from [dependencies]`,
			);
		}
	}

	for (const Plugin of DeclaredPlugins) {
		if (!UsedPlugins.has(Plugin)) {
			Report.Warn(
				"declared tauri-plugin crate is not referenced in Mountain source",
				Plugin,
			);
		}
	}

	Report.Check(
		"every used tauri-plugin crate is declared in Element/Mountain/Cargo.toml",
		[...UsedPlugins].every((Plugin) => DeclaredPlugins.includes(Plugin)),
		`used=[${[...UsedPlugins].sort().join(", ")}] declared=[${DeclaredPlugins.sort().join(", ")}]`,
	);

	// Root [patch.crates-io] tauri paths exist.
	const RootCargo = ReadToml("Cargo.toml", join(Root, "Cargo.toml"));
	const Patches =
		RootCargo?.patch?.["crates-io"] &&
		typeof RootCargo.patch["crates-io"] === "object"
			? RootCargo.patch["crates-io"]
			: {};
	let PatchChecked = 0;

	for (const [Crate, Spec] of Object.entries(Patches)) {
		if (!Crate.startsWith("tauri")) continue;

		if (Spec && typeof Spec === "object" && typeof Spec.path === "string") {
			PatchChecked++;

			if (!Exists(join(Root, Spec.path))) {
				Report.Error(
					"root Cargo.toml [patch.crates-io] tauri path exists",
					`${Crate} -> ${Spec.path}`,
				);
			}
		}
	}

	Report.Info(
		"root tauri patches",
		`${PatchChecked} vendored tauri patch path(s) checked`,
	);

	// ---- 2. Tauri configs and assets --------------------------------------

	const FullConfigs = new Set(["tauri.conf.json", "tauri.conf.prod.json"]);
	const ConfigFiles = [
		"tauri.conf.json",
		"tauri.conf.prod.json",
		"tauri.microsoftstore.conf.json",
	];

	for (const File of ConfigFiles) {
		const Path = join(Mountain, File);

		if (!IsFile(Path)) {
			Report.Error(`read ${File}`, "missing");

			continue;
		}

		const Parsed = ReadJson(Path);

		if (!Parsed.Ok) {
			Report.Error(`parse ${File}`, Parsed.Error);

			continue;
		}

		const Config = Parsed.Value;

		Report.Pass(`parse ${File}`);

		if (FullConfigs.has(File)) {
			const Missing = [
				"app",
				"build",
				"bundle",
				"identifier",
				"productName",
				"version",
			].filter(
				(Key) =>
					Config?.[Key] === undefined ||
					Config?.[Key] === null ||
					Config?.[Key] === "",
			);

			Report.Check(
				`${File} carries the full Tauri config shape`,
				Missing.length === 0,
				Missing.length ? `missing: ${Missing.join(", ")}` : "",
			);
		}

		const Bundle = Config?.bundle ?? {};
		const Icons = Array.isArray(Bundle.icon) ? Bundle.icon : [];

		for (const Icon of Icons) {
			if (typeof Icon !== "string") continue;

			Report.Check(
				`${File} icon Element/Mountain/${Icon} exists`,
				IsFile(join(Mountain, Icon)),
			);
		}

		const ExternalBins = Array.isArray(Bundle.externalBin)
			? Bundle.externalBin
			: [];

		for (const Entry of ExternalBins) {
			if (typeof Entry !== "string") continue;

			const Directory = dirname(join(Mountain, Entry));
			const Base = Entry.split("/").pop();
			let Siblings = [];

			try {
				Siblings = readdirSync(Directory);
			} catch {
				Siblings = [];
			}

			const Present =
				Siblings.includes(Base) ||
				Siblings.includes(`${Base}.exe`) ||
				Siblings.some((Each) => Each.startsWith(`${Base}-`));

			Report.Check(
				`${File} externalBin '${Entry}' has a staged binary`,
				Present,
				Present
					? ""
					: `no ${Base}, ${Base}.exe or ${Base}-* in ${Directory}`,
			);
		}

		if (
			typeof Bundle.licenseFile === "string" &&
			Bundle.licenseFile.length > 0
		) {
			Report.Check(
				`${File} licenseFile '${Bundle.licenseFile}' exists`,
				IsFile(join(Mountain, Bundle.licenseFile)),
			);
		}

		const Entitlements = Bundle?.macOS?.entitlements;

		if (
			typeof Entitlements === "string" &&
			Entitlements.length > 0
		) {
			Report.Check(
				`${File} macOS entitlements '${Entitlements}' exists`,
				IsFile(resolve(Mountain, Entitlements)),
			);
		}

		const FrontendDist = Config?.build?.frontendDist;

		if (typeof FrontendDist === "string" && FrontendDist.length > 0) {
			const Target = resolve(Mountain, FrontendDist);

			if (IsDirectory(Target)) {
				Report.Pass(
					`${File} frontendDist exists (${FrontendDist})`,
				);
			} else {
				Report.Warn(
					`${File} frontendDist`,
					`${FrontendDist} (${Target}) is not built yet`,
				);
			}
		}

		const BuildFeatures = Array.isArray(Config?.build?.features)
			? Config.build.features
			: [];

		for (const Feature of BuildFeatures) {
			Report.Check(
				`${File} build.features '${Feature}' is declared in Mountain Cargo.toml`,
				MountainFeatures.has(Feature),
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
		Usage: "Usage: node Script/Validate/CheckTauriConfig.mjs [--Strict] [--Json] [--Quiet]",
	});
}
