#!/usr/bin/env node
/**
 * # Script/KnowledgeDce.mjs: the central stateful, knowledge-driven build-time DCE machine
 *
 * One read-only-in-spirit pipeline that ingests the facts Land already parses
 * (generated profile descriptors + resolved profile environments, the generated
 * Tier table, the channel/route mirrors, the shared define table and the Rest
 * fact tree), joins them into a knowledge graph, evaluates the per-profile and
 * per-flavor-overlay decisions, and emits a content-addressed DCE plan plus a
 * certificate. Nothing is parsed twice: every input is an existing generated or
 * authored artefact, and the service graph is delegated to `ServiceGraph.mjs`.
 *
 * ## Stages (each keyed by a digest of its inputs and its predecessor)
 *
 * 1. `ingest`   - parse every source into normalized values + sha256 digests.
 * 2. `knowledge`- join them into one graph (capabilities, profiles, prefixes,
 *                 defines, facts, overlays). Digest = canonical graph hash.
 * 3. `decide`   - per profile and per profile x tier-changing overlay:
 *                 resolved tiers, define literals, prefix -> tier dispatch,
 *                 node/websocket prefixes, dead branches, reachable sides.
 * 4. `services` - optional: `ServiceGraph.Validate()` + `ProfileReachability()`
 *                 reduced to a compact per-sides prune view (cached in State).
 * 5. `plan`     - the DCE plan (Plan.json) and its certificate.
 * 6. `emit`     - write only when the bytes differ; `--Check` writes nothing and
 *                 fails when any on-disk artefact is stale.
 *
 * ## Invalidation
 *
 * `StageKey = sha256([MachineVersion, stage, ...inputDigests, predecessorKey])`.
 * Editing any input changes the ingest digest, which changes every downstream
 * key; bumping `MachineVersion` invalidates every stage. The service-graph
 * stage is keyed by the fact digests + the `ServiceGraph.mjs` digest + stat
 * digests of the trees it reads, and its compact result is reused from
 * `State.json` when the key still matches (it is the only slow stage).
 *
 * ## Outputs (under `.config/land/generated/knowledge-dce/`)
 *
 * - `Plan.json`: `{ Version, Summary, Profiles, Variants, Services, Overlays }`.
 *   `Profiles[<name>].Defines` maps a define name to the exact JS literal a
 *   bundler should substitute; `DynamicDefines` names literals that are not
 *   frozen (`__INCREMENT__` for non-production without an explicit Increment).
 *   `Summary.ProfileAssets[<name>]` is `{ EmbeddedAssets, SchemeAssets }`
 *   derived from the resolved host (`Build::Resolution::Host::Resolve`:
 *   `Tauri-Server` for `Product=Server`, `Tauri` for `FileSystem` without the
 *   `Embedded`/`Minimal` preset, otherwise `Tauri-Embed`).
 *   `Summary.ProfileIpcTiers[<name>]` is `{ Tiers, Prefixes,
 *   ReachableRoutePrefixes }`: the distinct dispatch values (plus the global
 *   IPC fallback), every dispatch prefix, and the prefixes that resolve to a
 *   host tier (`Mountain`/`Node`/`NodeDeferred`/`WebSocket`).
 *   `Variants["<profile>+<Overlay>"]` applies one tier-changing flavor overlay
 *   on top of the profile tiers and records only the delta against the
 *   profile: `ChangedTiers` (resolved tiers = `Profiles[Profile].Tiers`
 *   overlaid with `ChangedTiers`), `Defines` (only literals that differ from
 *   `Profiles[Profile].Defines`), `RouteDispatch`/`FallbackPrefixes` (null
 *   when unchanged), `NodePrefixes`, `DeadBranches`.
 * - `Certificate.json`: input digests, stage keys/digests, plan digest,
 *   invariant results and counts. Deterministic for a given input set.
 * - `State.json`: the content-addressed cache (stage keys + cached service
 *   graph result). Not part of the certificate.
 * - `Element/Wind/Source/Service/TauriMainProcessService/Tier/Generated/RouteDispatch.ts`:
 *   generated static dispatch helper consumed by Sky's define block and Wind's
 *   `_ResolveTierForRoute.ts` (define `__LAND_ROUTE_DISPATCH__`).
 *
 * ## Limits
 *
 * - Does not run the route resolver (`ResolveRoute`) itself; it evaluates the
 *   tier/define/dispatch consequences from the generated resolved environments
 *   and the generated Tier/Channel tables. `__LAND_ROUTE__` and the page/shell
 *   selection defines remain owned by Sky's `astro.config.ts`.
 * - Extension entry/dependency closure and payload-level pruning are reported
 *   as deferred opportunities, not computed here.
 * - Service pruning is a plan (candidates + disabled impact); it does not
 *   mutate Rest's `Disable::Witness` or the compile pipeline.
 */

import { createHash } from "node:crypto";
import {
	existsSync,
	mkdirSync,
	readFileSync,
	readdirSync,
	statSync,
	writeFileSync,
} from "node:fs";
import { dirname, join, relative, sep } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

import { ExtractRustDefineTable } from "./Validate/lib/Extract.mjs";

/** Bump when a semantic change alters the emitted plan. */
export const MachineVersion = "knowledge-dce/5";

/** Generated output directory, relative to the Land root. */
export const ArtifactDirectory = ".config/land/generated/knowledge-dce";

/** Generated Rust-side profile descriptors (96 profiles). */
export const ProfileDescriptorsSource =
	".config/land/generated/Profile_Descriptors.rs";

/** Generated resolved profile environments, one `<name>.toml` per profile. */
export const ProfileEnvDirectory = ".config/land/generated/profiles";

/** Generated capability tier table (allowed values + defaults). */
export const TierTableSource = "Element/Wind/Source/Utility/Tier.ts";

/** Generated channel route mirror (`ChannelRouteTier`, aliases, predicates). */
export const ChannelRouteMapSource = "Element/Wind/Source/IPC/ChannelRouteMap.ts";

/** Generated channel registry (owns the route-prefix list). */
export const ChannelRegistrySource = "Element/Wind/Source/IPC/Channel.ts";

/** Authored Mountain-owned prefix pins (`new Set([...])`). */
export const MountainOwnedSource =
	"Element/Wind/Source/Service/TauriMainProcessService/Tier/_IsMountainOwnedRoute.ts";

/** Authored shim-level union (`None | Proxy | Replace | Own | Preempt`). */
export const ShimLevelSource = "Element/Wind/Source/Shim/Type/ShimLevel.ts";

/** Authored flavor overlay tier deltas. */
export const OverlaysSource =
	"Element/Wind/Source/Configuration/Route/Value/Overlays.ts";

/** Shared define vocabulary (single source of truth for the TS mirror). */
export const DefineTableSource =
	"Element/Common/Configuration/Source/Runtime/Build/Define/Table.rs";

/** Generated Rest fact tree. */
export const FactsDirectory = "Element/Rest/Generated/Fact";

/** Fact tables ingested as knowledge. */
export const FactTables = ["services", "consumers", "channels", "commands", "meta"];

/** Generated Wind helper consumed by Sky and `_ResolveTierForRoute.ts`. */
export const RouteDispatchGenerated =
	"Element/Wind/Source/Service/TauriMainProcessService/Tier/Generated/RouteDispatch.ts";

/** Trees `ServiceGraph.Validate` reads, stat-digested for the service cache key. */
export const ServiceGraphInputTrees = [
	"Dependency/Microsoft/Dependency/Editor/src",
	"Element/Sky/Source",
	"Element/Wind/Source",
	"Element/Mountain/Configuration/Source",
];

/** Read one repo-relative UTF-8 file. */
function ReadText(Root, RelativePath) {
	return readFileSync(join(Root, ...RelativePath.split("/")), "utf8");
}

/** Normalize a path to forward slashes. */
function Slash(Path) {
	return String(Path).split(sep).join("/").replaceAll("\\", "/");
}

/** Lowercase hex sha256 of a UTF-8 string. */
export function Sha256(Text) {
	return createHash("sha256").update(String(Text), "utf8").digest("hex");
}

/** Stable stringify with recursively sorted object keys (for digests). */
export function CanonicalJson(Value) {
	if (Array.isArray(Value)) {
		return `[${Value.map((Each) => CanonicalJson(Each)).join(",")}]`;
	}
	if (Value !== null && typeof Value === "object") {
		return `{${Object.keys(Value)
			.sort()
			.map((Key) => `${JSON.stringify(Key)}:${CanonicalJson(Value[Key])}`)
			.join(",")}}`;
	}
	return JSON.stringify(Value ?? null);
}

/** Recursively sort object keys so emitted JSON text is deterministic. */
function SortKeys(Value) {
	if (Array.isArray(Value)) return Value.map((Each) => SortKeys(Each));
	if (Value !== null && typeof Value === "object") {
		const Out = {};
		for (const Key of Object.keys(Value).sort()) {
			Out[Key] = SortKeys(Value[Key]);
		}
		return Out;
	}
	return Value;
}

/** Deterministic pretty JSON with a trailing newline. */
export function PrettyJson(Value) {
	return `${JSON.stringify(SortKeys(Value), null, 2)}\n`;
}

/** Deterministic compact JSON (sorted keys) with a trailing newline. */
export function CompactJson(Value) {
	return `${JSON.stringify(SortKeys(Value))}\n`;
}

/** Inner text of the balanced `{...}` starting at `Start`; `End` is the closing index. */
function Balanced(Text, Start) {
	let Depth = 0;
	let InString = false;
	let Quote = "";
	for (let Index = Start; Index < Text.length; Index++) {
		const Character = Text[Index];
		if (InString) {
			if (Character === "\\") {
				Index++;
				continue;
			}
			if (Character === Quote) InString = false;
			continue;
		}
		if (Character === '"' || Character === "'" || Character === "`") {
			InString = true;
			Quote = Character;
			continue;
		}
		if (Character === "{") Depth++;
		else if (Character === "}") {
			Depth--;
			if (Depth === 0) {
				return { Inner: Text.slice(Start + 1, Index), End: Index };
			}
		}
	}
	return { Inner: "", End: -1 };
}

/** Parse `"key": "value"` / `key: "value"` pairs out of a TS object slice. */
function ParseStringMap(Slice) {
	const Out = {};
	const Pattern =
		/(?:"([^"]+)"|([A-Za-z_$][\w$]*))\s*:\s*"((?:[^"\\]|\\.)*)"/g;
	for (const Match of Slice.matchAll(Pattern)) {
		Out[Match[1] ?? Match[2]] = JSON.parse(`"${Match[3]}"`);
	}
	return Out;
}

/** Parse the generated `Profile_Descriptors.rs` table into descriptor objects. */
export function ParseProfileDescriptors(Text) {
	const Descriptors = [];
	for (const Block of Text.split("super::Descriptor {").slice(1)) {
		const End = Block.indexOf("},");
		const Body = End === -1 ? Block : Block.slice(0, End);
		const Fields = {};
		const Pattern =
			/([A-Za-z_][A-Za-z0-9_]*)\s*:\s*("(?:[^"\\]|\\.)*"|&\[[^\]]*\]|true|false|-?\d+)/g;
		for (const Match of Body.matchAll(Pattern)) {
			const [, Key, Raw] = Match;
			if (Raw.startsWith('"')) {
				Fields[Key] = JSON.parse(Raw);
			} else if (Raw.startsWith("&[")) {
				Fields[Key] = [...Raw.matchAll(/"((?:[^"\\]|\\.)*)"/g)].map(
					(Each) => JSON.parse(`"${Each[1]}"`),
				);
			} else if (Raw === "true" || Raw === "false") {
				Fields[Key] = Raw === "true";
			} else {
				Fields[Key] = Number(Raw);
			}
		}
		if (typeof Fields.Name === "string") Descriptors.push(Fields);
	}
	Descriptors.sort((Left, Right) => Left.Name.localeCompare(Right.Name));
	return Descriptors;
}

/** Parse one generated profile `.toml` into `{ build, env }` string maps. */
export function ParseProfileEnv(Text) {
	const Sections = { build: {}, env: {} };
	let Section = null;
	for (const Line of Text.split(/\r?\n/)) {
		const Trimmed = Line.trim();
		if (Trimmed.startsWith("[") && Trimmed.endsWith("]")) {
			Section = Trimmed.slice(1, -1).trim();
			continue;
		}
		if (!Section || Trimmed === "" || Trimmed.startsWith("#")) continue;
		const Match = Trimmed.match(/^([A-Za-z_][A-Za-z0-9_]*)\s*=\s*(.+)$/);
		if (!Match) continue;
		const [, Key, Raw] = Match;
		let Value;
		if (Raw.startsWith('"')) {
			try {
				Value = JSON.parse(Raw);
			} catch {
				Value = Raw.slice(1, Raw.lastIndexOf('"'));
			}
		} else {
			Value = Raw;
		}
		if (Sections[Section]) Sections[Section][Key] = String(Value);
	}
	return Sections;
}

/**
 * Parse the generated `Utility/Tier.ts`: allowed values per `Tier<Cap>Value`
 * union and one row per capability (`Pick<Tier<Cap>Value>("Cap", "Default", ...)`).
 */
export function ParseTierTable(Text) {
	const Allowed = new Map();
	for (const Match of Text.matchAll(
		/export type Tier([A-Za-z0-9_]+)Value\s*=\s*([^;]+);/g,
	)) {
		Allowed.set(
			Match[1],
			[...Match[2].matchAll(/"([^"]*)"/g)].map((Each) => Each[1]),
		);
	}
	const Rows = new Map();
	for (const Match of Text.matchAll(
		/([A-Za-z_][A-Za-z0-9_]*)\s*:\s*Pick<\s*Tier([A-Za-z0-9_]+)Value\s*>\s*\(\s*"([^"]+)"\s*,\s*"([^"]*)"\s*,/g,
	)) {
		const [, Key, TypeCapability, Capability, Default] = Match;
		Rows.set(Capability, {
			Key,
			TypeCapability,
			Default,
			Allowed: Allowed.get(TypeCapability) ?? [],
		});
	}
	return { Allowed, Rows };
}

/** Parse `ChannelRouteMap.ts` into `{ Tier, Alias, PredicatePrefixes }`. */
export function ParseChannelRouteMap(Text) {
	const SliceObject = (Marker) => {
		const Start = Text.indexOf(Marker);
		if (Start === -1) return "";
		const Open = Text.indexOf("{", Start);
		if (Open === -1) return "";
		const Block = Balanced(Text, Open);
		return Block.Inner;
	};
	const PredicateMatch = Text.match(
		/export const RoutePredicatePrefixes[^=]*=\s*\[([^\]]*)\]/,
	);
	return {
		Tier: ParseStringMap(SliceObject("export const ChannelRouteTier")),
		Alias: ParseStringMap(SliceObject("export const ChannelRouteAlias")),
		PredicatePrefixes: PredicateMatch
			? [...PredicateMatch[1].matchAll(/"([^"]+)"/g)].map((Each) => Each[1])
			: [],
	};
}

/**
 * Route prefixes from the generated `Channel` registry, using the exact
 * `Wire.slice(0, Wire.indexOf(":"))` projection `IPC/ChannelRoute.ts` uses.
 */
export function ParseChannelPrefixes(Text) {
	const Prefixes = new Set();
	for (const Match of Text.matchAll(
		/^\s*[A-Za-z_$][\w$]*\s*:\s*"([^"]+)"/gm,
	)) {
		const Wire = Match[1];
		Prefixes.add(Wire.slice(0, Wire.indexOf(":")));
	}
	return [...Prefixes].sort();
}

/** Parse the Mountain-owned prefix pins from `_IsMountainOwnedRoute.ts`. */
export function ParseMountainOwnedRoutes(Text) {
	const Match = Text.match(/new Set\(\s*\[([^\]]*)\]/);
	if (!Match) return [];
	return [...Match[1].matchAll(/"([^"]+)"/g)]
		.map((Each) => Each[1])
		.sort();
}

/** Parse the allowed shim levels from `Shim/Type/ShimLevel.ts`. */
export function ParseShimLevels(Text) {
	const Match = Text.match(/type\s+Type\s*=\s*([^;]+);/);
	if (!Match) return [];
	return [...Match[1].matchAll(/"([^"]+)"/g)].map((Each) => Each[1]);
}

/**
 * Parse the flavor overlays from `Overlays.ts`: `{ <Name>: { Tiers: {...},
 * ProductFlavor: "..." | null } }`. Only the tier/ProductFlavor delta matters
 * for build decisions.
 */
export function ParseOverlays(Text) {
	const Marker = Text.indexOf("= {");
	if (Marker === -1) return {};
	const Open = Text.indexOf("{", Marker);
	if (Open === -1) return {};
	const Outer = Balanced(Text, Open);
	const Out = {};
	const Inner = Outer.Inner;
	let Index = 0;
	while (Index < Inner.length) {
		const Match = Inner.slice(Index).match(
			/^\s*(?:"([^"]+)"|([A-Za-z_$][\w$]*))\s*:\s*\{/,
		);
		if (!Match) {
			Index++;
			continue;
		}
		const Key = Match[1] ?? Match[2];
		const BlockStart = Index + Match[0].length - 1;
		const Block = Balanced(Inner, BlockStart);
		if (Block.End === -1) break;
		const BlockText = Block.Inner;
		const Tiers = {};
		const TiersMatch = BlockText.match(/Tiers\s*:\s*\{/);
		if (TiersMatch) {
			const TiersOpen = BlockText.indexOf(
				"{",
				TiersMatch.index + TiersMatch[0].length - 1,
			);
			const TiersBlock = Balanced(BlockText, TiersOpen);
			Object.assign(Tiers, ParseStringMap(TiersBlock.Inner));
		}
		const FlavorMatch = BlockText.match(/ProductFlavor\s*:\s*"([^"]+)"/);
		Out[Key] = {
			Tiers,
			ProductFlavor: FlavorMatch ? FlavorMatch[1] : null,
		};
		Index = Block.End + 1;
	}
	return Out;
}

/**
 * Stage 1 (`ingest`): read every source once, parse it, and digest the raw
 * bytes. Returns `{ Values, Digests }` where `Digests` is keyed by the
 * repo-relative source path (the fact tree and profile-env directory are
 * folded into one digest each).
 */
export function Ingest(Root) {
	const Raw = {};
	for (const Source of [
		ProfileDescriptorsSource,
		TierTableSource,
		ChannelRouteMapSource,
		ChannelRegistrySource,
		MountainOwnedSource,
		ShimLevelSource,
		OverlaysSource,
		DefineTableSource,
	]) {
		Raw[Source] = ReadText(Root, Source);
	}

	const ProfileEnvNames = existsSync(join(Root, ...ProfileEnvDirectory.split("/")))
		? readdirSync(join(Root, ...ProfileEnvDirectory.split("/")))
				.filter((Name) => Name.endsWith(".toml"))
				.sort()
		: [];
	const ProfileEnvRaw = Object.fromEntries(
		ProfileEnvNames.map((Name) => [
			Name.slice(0, -5),
			ReadText(Root, `${ProfileEnvDirectory}/${Name}`),
		]),
	);

	const FactRaw = Object.fromEntries(
		FactTables.map((Name) => [
			Name,
			ReadText(Root, `${FactsDirectory}/${Name}.json`),
		]),
	);

	const Values = {
		ProfileDescriptors: ParseProfileDescriptors(Raw[ProfileDescriptorsSource]),
		ProfileEnvs: Object.fromEntries(
			Object.entries(ProfileEnvRaw).map(([Name, Text]) => [
				Name,
				ParseProfileEnv(Text),
			]),
		),
		TierTable: ParseTierTable(Raw[TierTableSource]),
		ChannelRoute: ParseChannelRouteMap(Raw[ChannelRouteMapSource]),
		ChannelPrefixes: ParseChannelPrefixes(Raw[ChannelRegistrySource]),
		MountainOwnedRoutes: ParseMountainOwnedRoutes(Raw[MountainOwnedSource]),
		ShimLevels: ParseShimLevels(Raw[ShimLevelSource]),
		Overlays: ParseOverlays(Raw[OverlaysSource]),
		DefineTable: ExtractRustDefineTable(Raw[DefineTableSource]),
		Facts: {
			Services: JSON.parse(FactRaw.services),
			Consumers: JSON.parse(FactRaw.consumers),
			Channels: JSON.parse(FactRaw.channels),
			Commands: JSON.parse(FactRaw.commands),
			Meta: JSON.parse(FactRaw.meta),
		},
	};

	const Digests = {};
	for (const Source of Object.keys(Raw)) Digests[Source] = Sha256(Raw[Source]);
	Digests[`${FactsDirectory}/*`] = Sha256(
		CanonicalJson(
			Object.fromEntries(
				FactTables.map((Name) => [Name, Sha256(FactRaw[Name])]),
			),
		),
	);
	Digests[`${ProfileEnvDirectory}/*`] = Sha256(
		CanonicalJson(
			Object.fromEntries(
				Object.entries(ProfileEnvRaw).map(([Name, Text]) => [
					Name,
					Sha256(Text),
				]),
			),
		),
	);

	return { Values, Digests };
}

/**
 * Stage 2 (`knowledge`): join the ingested values into one graph. The graph is
 * the only thing downstream stages read; its canonical digest is the stage
 * digest.
 */
export function BuildKnowledge(Values) {
	const Capabilities = {};
	for (const [Capability, Row] of [...Values.TierTable.Rows.entries()].sort(
		([Left], [Right]) => Left.localeCompare(Right),
	)) {
		Capabilities[Capability] = {
			Allowed: [...Row.Allowed].sort(),
			Default: Row.Default,
			Key: Row.Key,
			TypeCapability: Row.TypeCapability,
		};
	}

	const ServiceRows = Array.isArray(Values.Facts.Services)
		? Values.Facts.Services
		: [];
	const ServicesBySide = {};
	for (const Row of ServiceRows) {
		const Side = String(Row.Side ?? "unknown");
		ServicesBySide[Side] = (ServicesBySide[Side] ?? 0) + 1;
	}

	const Overlays = {};
	for (const [Name, Row] of Object.entries(Values.Overlays).sort(
		([Left], [Right]) => Left.localeCompare(Right),
	)) {
		Overlays[Name] = {
			Tiers: { ...Row.Tiers },
			ProductFlavor: Row.ProductFlavor,
			TierChanging: Object.keys(Row.Tiers).length > 0,
		};
	}

	const Graph = {
		Capabilities,
		ShimLevels: [...Values.ShimLevels],
		Overlays,
		OverlayNames: Object.keys(Overlays).sort(),
		TierChangingOverlays: Object.keys(Overlays)
			.filter((Name) => Overlays[Name].TierChanging)
			.sort(),
		ChannelRouteTier: { ...Values.ChannelRoute.Tier },
		ChannelRouteAlias: { ...Values.ChannelRoute.Alias },
		RoutePredicatePrefixes: [...Values.ChannelRoute.PredicatePrefixes],
		ChannelPrefixes: [...Values.ChannelPrefixes],
		MountainOwnedRoutes: [...Values.MountainOwnedRoutes],
		DefineTable: Values.DefineTable.map((Row) => ({ ...Row })),
		Profiles: Object.fromEntries(
			Values.ProfileDescriptors.map((Descriptor) => [
				Descriptor.Name,
				{ ...Descriptor },
			]),
		),
		ProfileNames: Values.ProfileDescriptors.map((Descriptor) => Descriptor.Name),
		Facts: {
			Services: ServiceRows.length,
			Consumers: Array.isArray(Values.Facts.Consumers)
				? Values.Facts.Consumers.length
				: 0,
			Channels: Array.isArray(Values.Facts.Channels)
				? Values.Facts.Channels.length
				: 0,
			Commands: Array.isArray(Values.Facts.Commands)
				? Values.Facts.Commands.length
				: 0,
			ServicesBySide,
			ServiceIds: ServiceRows.map((Row) => Row.ID).sort(),
		},
	};

	return Graph;
}

/** Resolve the shared define vocabulary for one environment (mirrors `Build::Define::Resolve`). */
function ResolveSharedDefines(Env, Table) {
	const DevFlag = () => {
		const Explicit = Env["__DEV__"]?.trim();
		if (Explicit === "true") return true;
		if (Explicit === "false") return false;
		return (
			Env["NODE_ENV"] !== "production" || Env["TAURI_ENV_DEBUG"] === "true"
		);
	};
	const Out = {};
	const Dynamic = [];
	for (const Row of Table) {
		if (Row.Kind === "Dev") {
			if (Row.Define === "__TRACK_DISPOSABLES__") {
				const Explicit = Env["__TRACK_DISPOSABLES__"]?.trim();
				Out[Row.Define] = String(
					Explicit === "true"
						? true
						: Explicit === "false"
							? false
							: DevFlag(),
				);
			} else {
				Out[Row.Define] = String(DevFlag());
			}
		} else if (Row.Kind === "Build") {
			const Explicit = Env["__INCREMENT__"]?.trim();
			const Production = Env["NODE_ENV"] === "production";
			const Supplied = Env["Increment"]?.trim();
			if (Explicit) {
				Out[Row.Define] = JSON.stringify(Explicit);
			} else if (Supplied) {
				Out[Row.Define] = JSON.stringify(
					`${Production ? "PRODUCTION" : "DEVELOPMENT"}-${Supplied}`,
				);
			} else if (Production) {
				Out[Row.Define] = JSON.stringify("PRODUCTION-Unversioned");
			} else {
				// Non-production without an explicit increment uses the clock.
				Out[Row.Define] = null;
				Dynamic.push(Row.Define);
			}
		} else if (Row.Kind === "Env") {
			Out[Row.Define] = JSON.stringify(Env[Row.Env] ?? Row.Default);
		}
	}
	return { Out, Dynamic };
}

/** Reachable service sides for one profile descriptor. */
export function ReachableSidesOf(Descriptor) {
	const Sides = [];
	const Browser = Descriptor.Workbench !== "None";
	const Node =
		["CocoonNode", "ServerNode"].includes(Descriptor.ExtensionHost) ||
		Descriptor.Shell === "Node" ||
		["Server", "RemoteWeb"].includes(Descriptor.Workbench);
	if (Browser) Sides.push("browser");
	if (Node) Sides.push("node");
	return Sides;
}

/**
 * Resolved host adapter for one profile, mirroring `Build::Resolution::Host::Resolve`:
 * `Product=Server` -> `Tauri-Server`; `TierSchemeAssets=FileSystem` without the
 * `Embedded`/`Minimal` preset -> `Tauri`; otherwise `Tauri-Embed`. The frontend
 * is embedded in the binary when the host is `Tauri-Embed`, or when `Tauri` is
 * forced to embed by the `Embedded`/`Minimal` preset.
 */
export function ResolveHostOf(Descriptor, Env, Tiers) {
	const EmbeddedPreset = ["Embedded", "Minimal"].includes(
		Env["LandPreset"] ?? Descriptor.Preset,
	);
	const Product = Env["Product"] ?? Descriptor.Product ?? "";
	const SchemeAssets = Tiers["SchemeAssets"] ?? "Embedded";
	const Host =
		Product === "Server"
			? "Tauri-Server"
			: SchemeAssets === "FileSystem" && !EmbeddedPreset
				? "Tauri"
				: "Tauri-Embed";
	return {
		Host,
		EmbeddedAssets: Host === "Tauri-Embed" || (Host === "Tauri" && EmbeddedPreset),
		SchemeAssets,
	};
}

/** Decide one profile (optionally under one flavor overlay's tier delta). */
function DecideOne(Descriptor, Env, Overlay, Values) {
	const Tiers = {};
	const InvalidTiers = [];
	const Known = Values.TierTable.Rows;

	for (const [Capability, Row] of [...Known.entries()].sort(([Left], [Right]) =>
		Left.localeCompare(Right),
	)) {
		const Raw = Env[`Tier${Capability}`];
		Tiers[Capability] =
			Raw !== undefined && Raw !== "" ? Raw : Row.Default;
	}

	const ShimRaw = Env["TierShim"];
	Tiers["Shim"] =
		ShimRaw !== undefined && ShimRaw !== "" ? ShimRaw : "None";

	const TierExtras = [];
	for (const Key of Object.keys(Env).sort()) {
		if (!/^Tier[A-Za-z0-9]+$/.test(Key)) continue;
		const Capability = Key.slice(4);
		if (Known.has(Capability) || Capability === "Shim") continue;
		Tiers[Capability] = Env[Key];
		TierExtras.push(Capability);
	}

	if (Overlay) {
		for (const [Capability, Value] of Object.entries(Overlay.Tiers)) {
			Tiers[Capability] = Value;
		}
	}

	for (const [Capability, Value] of Object.entries(Tiers).sort(
		([Left], [Right]) => Left.localeCompare(Right),
	)) {
		const Row = Known.get(Capability);
		const Allowed =
			Capability === "Shim"
				? Values.ShimLevels
				: Row
					? Row.Allowed
					: null;
		if (Allowed && !Allowed.includes(Value)) {
			InvalidTiers.push({ Capability, Value, Allowed });
		}
	}

	const Ipc = Tiers["IPC"] ?? "Mountain";
	const RouteTier = {};
	for (const [Prefix, Capability] of Object.entries(
		Values.ChannelRoute.Tier,
	).sort(([Left], [Right]) => Left.localeCompare(Right))) {
		RouteTier[Prefix] = Tiers[Capability] ?? "Mountain";
	}
	const Dispatch = { ...RouteTier };
	for (const Prefix of Values.MountainOwnedRoutes) Dispatch[Prefix] = "Mountain";
	const RouteDispatch = Object.fromEntries(
		Object.keys(Dispatch)
			.sort()
			.map((Key) => [Key, Dispatch[Key]]),
	);
	const FallbackPrefixes = Values.ChannelPrefixes.filter(
		(Prefix) => RouteDispatch[Prefix] === undefined,
	);
	const NodePrefixes = Object.keys(RouteDispatch).filter((Prefix) =>
		["Node", "NodeDeferred"].includes(RouteDispatch[Prefix]),
	);
	const WebSocketPrefixes = Object.keys(RouteDispatch).filter(
		(Prefix) => RouteDispatch[Prefix] === "WebSocket",
	);

	const Shared = ResolveSharedDefines(Env, Values.DefineTable);
	const Defines = { ...Shared.Out };
	for (const Capability of Object.keys(Tiers)) {
		Defines[`__LandTier_${Capability}__`] = JSON.stringify(Tiers[Capability]);
	}
	for (const Capability of Object.keys(Tiers)) {
		Defines[`import.meta.env.Tier${Capability}`] = JSON.stringify(
			Tiers[Capability],
		);
	}
	Defines["__LAND_ROUTE_TIER__"] = JSON.stringify(RouteTier);
	Defines["__LAND_ROUTE_DISPATCH__"] = JSON.stringify(RouteDispatch);
	Defines["__LAND_ROUTE_PREFIXES__"] = JSON.stringify(Values.ChannelPrefixes);
	const SortedDefines = Object.fromEntries(
		Object.keys(Defines)
			.sort()
			.map((Key) => [Key, Defines[Key]]),
	);

	const DeadBranches = [];
	if (Tiers["WebSocket"] === "Disabled" && WebSocketPrefixes.length === 0) {
		DeadBranches.push({
			Id: "websocket:mist-unreachable",
			Reason:
				"TierWebSocket=Disabled and no route prefix dispatches to WebSocket; the Mist WS transport is never selected.",
		});
	}
	if (Tiers["Shim"] === "None") {
		DeadBranches.push({
			Id: "shim:disabled",
			Reason:
				"TierShim=None; Shim gate IsEnabled folds to false and the Shim modules are unreachable.",
		});
	}
	if (Tiers["ExtensionHost"] === "Disabled") {
		DeadBranches.push({
			Id: "extension-host:disabled",
			Reason:
				"TierExtensionHost=Disabled; extension host process code is unreachable for this profile.",
		});
	}
	if (Tiers["IPC"] === "Mountain" && NodePrefixes.length === 0) {
		DeadBranches.push({
			Id: "ipc:node-fallback-unreachable",
			Reason:
				"TierIPC=Mountain and no route prefix dispatches to Node/NodeDeferred; the Cocoon fallback path is unreachable.",
		});
	}
	if (Tiers["IPC"] === "Node" && WebSocketPrefixes.length === 0) {
		DeadBranches.push({
			Id: "ipc:mountain-first-unreachable",
			Reason:
				"TierIPC=Node; every non-pinned prefix goes to Cocoon and only Mountain-owned pins reach Mountain.",
		});
	}
	if (
		["Node", "NodeDeferred"].includes(Tiers["IPC"]) &&
		!NodePrefixes.includes("__ipc__") &&
		Object.values(RouteDispatch).every((Value) => Value !== "Node")
	) {
		DeadBranches.push({
			Id: "dispatch:no-node-prefix",
			Reason:
				"No route prefix resolves to Node; only the global IPC fallback can reach the Node tier.",
		});
	}

	const HostInfo = ResolveHostOf(Descriptor, Env, Tiers);

	return {
		Descriptor: {
			Name: Descriptor.Name,
			Base: Descriptor.Base,
			Reactor: Descriptor.Reactor,
			CargoProfile: Descriptor.Cargo_Profile,
			Preset: Descriptor.Preset,
			Shell: Descriptor.Shell,
			Workbench: Descriptor.Workbench,
			ExtensionHost: Descriptor.ExtensionHost,
			Transport: Descriptor.Transport,
			PresetCompile: Descriptor.Preset_Compile,
			LandRoute: Descriptor.LandRoute,
			Variant: Descriptor.Variant,
			Pack: Descriptor.Pack,
			Boot: Descriptor.Boot,
			Product: Descriptor.Product,
			Flavor: Descriptor.Flavor,
			Icon: Descriptor.Icon,
			RouteFeatures: [...(Descriptor.Route_Features ?? [])],
			Features: [...(Descriptor.Features ?? [])],
			DevLog: Descriptor.DevLog,
		},
		Tiers,
		TierExtras,
		Host: HostInfo.Host,
		EmbeddedAssets: HostInfo.EmbeddedAssets,
		ProductFlavor:
			Overlay?.ProductFlavor ?? Env["ProductFlavor"] ?? Descriptor.Flavor ?? null,
		Defines: SortedDefines,
		DynamicDefines: Shared.Dynamic,
		RouteDispatch,
		FallbackPrefixes,
		NodePrefixes,
		WebSocketPrefixes,
		ReachableSides: ReachableSidesOf(Descriptor),
		DeadBranches,
		InvalidTiers,
	};
}

/**
 * Stage 3 (`decide`): evaluate every generated profile and every profile x
 * tier-changing flavor overlay (from `Overlays.ts`).
 */
export function DecideProfiles(Graph, Values) {
	const Profiles = {};
	for (const Name of Graph.ProfileNames) {
		const Descriptor = Values.ProfileDescriptors.find(
			(Each) => Each.Name === Name,
		);
		const Env = Values.ProfileEnvs[Name]?.env ?? {};
		Profiles[Name] = DecideOne(Descriptor, Env, null, Values);
	}

	const OverlayNames = Graph.TierChangingOverlays;
	const Variants = {};
	for (const Name of Graph.ProfileNames) {
		const Descriptor = Values.ProfileDescriptors.find(
			(Each) => Each.Name === Name,
		);
		const Env = Values.ProfileEnvs[Name]?.env ?? {};
		for (const OverlayName of OverlayNames) {
			const Decision = DecideOne(
				Descriptor,
				Env,
				{ Name: OverlayName, ...Values.Overlays[OverlayName] },
				Values,
			);
			Variants[`${Name}+${OverlayName}`] = {
				...Decision,
				Descriptor: undefined,
				Profile: Name,
				Overlay: OverlayName,
			};
		}
	}

	return { Profiles, Variants, OverlayNames };
}

/** Walk a directory collecting `relative:size:mtime` rows (skips build dirs). */
function TreeStatDigest(Directory) {
	const Rows = [];
	const Walk = (Current) => {
		let Entries;
		try {
			Entries = readdirSync(Current, { withFileTypes: true });
		} catch {
			return;
		}
		Entries.sort((Left, Right) => Left.name.localeCompare(Right.name));
		for (const Entry of Entries) {
			if (
				["node_modules", "Target", ".git", "dist", "target"].includes(
					Entry.name,
				)
			) {
				continue;
			}
			const Full = join(Current, Entry.name);
			if (Entry.isDirectory()) {
				Walk(Full);
			} else if (Entry.isFile()) {
				try {
					const Stat = statSync(Full);
					Rows.push(
						`${Slash(relative(Directory, Full))}:${Stat.size}:${Math.trunc(Stat.mtimeMs)}`,
					);
				} catch {
					// A file that vanished mid-walk is simply not part of the key.
				}
			}
		}
	};
	Walk(Directory);
	return Sha256(Rows.join("\n"));
}

/**
 * Stage 4 (`services`): reuse the static DI service graph. The expensive
 * `Validate()` result is cached in `State.json` under a key built from the
 * fact digests, the `ServiceGraph.mjs` digest and stat digests of the trees it
 * reads. Returns `{ Key, Reused, Result, Error? }`.
 */
async function AnalyzeServices(Root, Ingested, Decisions, Previous) {
	const ScriptPath = join(Root, "Script", "ServiceGraph.mjs");
	const ScriptText = existsSync(ScriptPath)
		? readFileSync(ScriptPath, "utf8")
		: "";
	const TreeDigests = {};
	for (const Tree of ServiceGraphInputTrees) {
		TreeDigests[Tree] = TreeStatDigest(join(Root, ...Tree.split("/")));
	}
	const Key = Sha256(
		CanonicalJson([
			MachineVersion,
			"services",
			Ingested.Digests[`${FactsDirectory}/*`],
			Sha256(ScriptText),
			TreeDigests,
		]),
	);

	if (Previous?.Services?.Key === Key && Previous.Services.Result) {
		return { Key, Reused: true, Result: Previous.Services.Result };
	}

	try {
		const Module = await import(pathToFileURL(ScriptPath).href);
		if (typeof Module.Validate !== "function") {
			return { Key, Reused: false, Result: null, Error: "ServiceGraph.mjs exports no Validate" };
		}
		const Result = Module.Validate(Root, { Witness: false });
		const SidesSets = new Set();
		for (const Decision of [
			...Object.values(Decisions.Profiles),
			...Object.values(Decisions.Variants),
		]) {
			SidesSets.add(Decision.ReachableSides.join("+"));
		}
		const BySides = {};
		for (const SidesKey of [...SidesSets].sort()) {
			const Sides = SidesKey === "" ? [] : SidesKey.split("+");
			let Candidates = [];
			if (typeof Module.ProfileReachability === "function") {
				const Reach = Module.ProfileReachability(Result, {
					ReachableSides: Sides,
				});
				Candidates = (Reach.pruneCandidates ?? []).map((Each) => ({
					id: Each.id,
					module: Each.module,
					side: Each.side,
				}));
			}
			BySides[SidesKey] = Candidates;
		}

		const DisabledModules = Array.isArray(Module.DisableWitnessModules)
			? [...Module.DisableWitnessModules]
			: [];
		// The witness is differential evidence only; audit its entries against the
		// vendored tree so a retired module path is reported, not hidden.
		const MissingWitnessModules = DisabledModules.filter(
			(ModulePath) =>
				!existsSync(
					join(
						Root,
						"Dependency",
						"Microsoft",
						"Dependency",
						"Editor",
						"src",
						...ModulePath.split("/"),
					),
				),
		);
		let DisabledImpact = [];
		if (
			typeof Module.DisabledImpact === "function" &&
			Result.Graph !== undefined
		) {
			DisabledImpact = Module.DisabledImpact(
				Result.Graph,
				DisabledModules,
			).map((Each) => ({
				service: Each.service,
				registrants: [...(Each.registrants ?? [])],
				consumersOutside: [...(Each.consumersOutside ?? [])],
			}));
		}

		const Compact = {
			Ok: !(Result.Findings ?? []).some((Each) => Each.severity === "error"),
			Errors: (Result.Findings ?? [])
				.filter((Each) => Each.severity === "error")
				.map((Each) => ({ id: Each.id, message: Each.message })),
			WarningCount: (Result.Findings ?? []).filter(
				(Each) => Each.severity !== "error",
			).length,
			Summary: Result.Summary ?? null,
			Unused: (Result.Analysis?.Unused ?? []).map((Each) => ({
				id: Each.id,
				module: Each.module,
				side: Each.side,
			})),
			BySides,
			DisabledModules,
			MissingWitnessModules,
			DisabledImpact,
		};
		return { Key, Reused: false, Result: Compact };
	} catch (Error) {
		return {
			Key,
			Reused: false,
			Result: null,
			Error: String(Error?.stack ?? Error),
		};
	}
}

/** Stage 5 (`plan`): assemble the DCE plan from the graph, decisions and services. */
export function BuildPlan(Graph, Decisions, Services) {
	const Profiles = {};
	for (const [Name, Decision] of Object.entries(Decisions.Profiles)) {
		Profiles[Name] = {
			Descriptor: Decision.Descriptor,
			Tiers: Decision.Tiers,
			TierExtras: Decision.TierExtras,
			Host: Decision.Host,
			EmbeddedAssets: Decision.EmbeddedAssets,
			ProductFlavor: Decision.ProductFlavor,
			Defines: Decision.Defines,
			DynamicDefines: Decision.DynamicDefines,
			RouteDispatch: Decision.RouteDispatch,
			FallbackPrefixes: Decision.FallbackPrefixes,
			NodePrefixes: Decision.NodePrefixes,
			WebSocketPrefixes: Decision.WebSocketPrefixes,
			ReachableSides: Decision.ReachableSides,
			DeadBranches: Decision.DeadBranches,
			InvalidTiers: Decision.InvalidTiers,
			PruneCandidates: Services?.Result
				? (Services.Result.BySides[Decision.ReachableSides.join("+")] ?? [])
				: [],
		};
	}

	const Variants = {};
	for (const [Name, Decision] of Object.entries(Decisions.Variants)) {
		const Base = Decisions.Profiles[Decision.Profile];
		const ChangedTiers = Object.fromEntries(
			Object.entries(Decision.Tiers).filter(
				([Capability, Value]) => Base.Tiers[Capability] !== Value,
			),
		);
		// Variants carry only what the overlay changed: the tier-dependent
		// defines whose literal differs from the profile's, and the dispatch
		// table only when the overlay actually moves a prefix. Everything else
		// is inherited from `Profiles[Profile]`.
		const ChangedDefines = Object.fromEntries(
			Object.entries(Decision.Defines).filter(
				([Define, Literal]) => Base.Defines[Define] !== Literal,
			),
		);
		const DispatchChanged =
			CanonicalJson(Decision.RouteDispatch) !==
			CanonicalJson(Base.RouteDispatch);
		Variants[Name] = {
			Profile: Decision.Profile,
			Overlay: Decision.Overlay,
			ProductFlavor: Decision.ProductFlavor,
			ChangedTiers,
			Defines: ChangedDefines,
			DynamicDefines: Decision.DynamicDefines,
			RouteDispatch: DispatchChanged ? Decision.RouteDispatch : null,
			FallbackPrefixes: DispatchChanged ? Decision.FallbackPrefixes : null,
			NodePrefixes: Decision.NodePrefixes,
			WebSocketPrefixes: Decision.WebSocketPrefixes,
			ReachableSides: Decision.ReachableSides,
			DeadBranches: Decision.DeadBranches,
			InvalidTiers: Decision.InvalidTiers,
		};
	}

	const DeadBranchProfiles = {};
	for (const Decision of Object.values(Decisions.Profiles)) {
		for (const Branch of Decision.DeadBranches) {
			DeadBranchProfiles[Branch.Id] =
				(DeadBranchProfiles[Branch.Id] ?? 0) + 1;
		}
	}
	const DeadBranchVariants = {};
	for (const Decision of Object.values(Decisions.Variants)) {
		for (const Branch of Decision.DeadBranches) {
			DeadBranchVariants[Branch.Id] =
				(DeadBranchVariants[Branch.Id] ?? 0) + 1;
		}
	}

	const HostTiers = new Set(["Mountain", "Node", "NodeDeferred", "WebSocket"]);
	const ProfileAssets = {};
	const ProfileIpcTiers = {};
	for (const [Name, Decision] of Object.entries(Decisions.Profiles)) {
		ProfileAssets[Name] = {
			EmbeddedAssets: Decision.EmbeddedAssets,
			SchemeAssets: Decision.Tiers["SchemeAssets"] ?? "Embedded",
		};
		const Prefixes = Object.keys(Decision.RouteDispatch).sort();
		ProfileIpcTiers[Name] = {
			Tiers: [
				...new Set([
					...Object.values(Decision.RouteDispatch),
					Decision.Tiers["IPC"] ?? "Mountain",
				]),
			].sort(),
			Prefixes,
			ReachableRoutePrefixes: Prefixes.filter((Prefix) =>
				HostTiers.has(Decision.RouteDispatch[Prefix]),
			),
		};
	}

	const Summary = {
		Profiles: Object.keys(Profiles).length,
		Variants: Object.keys(Variants).length,
		Capabilities: Object.keys(Graph.Capabilities).length,
		TierExtras: Object.keys(Profiles[Graph.ProfileNames[0]]?.Tiers ?? {}).filter(
			(Capability) => !Graph.Capabilities[Capability] && Capability !== "Shim",
		),
		SharedDefines: Graph.DefineTable.length,
		DefinesPerProfile: Object.keys(Profiles[Graph.ProfileNames[0]]?.Defines ?? {})
			.length,
		RoutePrefixes: Graph.ChannelPrefixes.length,
		PinnedPrefixes: Graph.MountainOwnedRoutes.length,
		Overlays: Graph.OverlayNames,
		TierChangingOverlays: Graph.TierChangingOverlays,
		DeadBranchProfiles,
		DeadBranchVariants,
		ProfileAssets,
		ProfileIpcTiers,
		Facts: {
			Services: Graph.Facts.Services,
			Consumers: Graph.Facts.Consumers,
			Channels: Graph.Facts.Channels,
			Commands: Graph.Facts.Commands,
			ServicesBySide: Graph.Facts.ServicesBySide,
		},
	};

	return {
		Version: MachineVersion,
		Summary,
		Overlays: Graph.Overlays,
		Profiles,
		Variants,
		Services: Services?.Result
			? {
					Ok: Services.Result.Ok,
					WarningCount: Services.Result.WarningCount,
					Summary: Services.Result.Summary,
					Unused: Services.Result.Unused,
					DisabledModules: Services.Result.DisabledModules,
					MissingWitnessModules: Services.Result.MissingWitnessModules,
					DisabledImpact: Services.Result.DisabledImpact,
				}
			: null,
	};
}

/** Validate every structural invariant the plan claims. */
export function ValidatePlan(Graph, Decisions, Plan, Values, Services) {
	const Invariants = [];
	const Add = (Id, Ok, Detail) => {
		Invariants.push({ Id, Ok: Boolean(Ok), Detail: String(Detail) });
	};

	const ProfileNames = Graph.ProfileNames;
	const ProfileDecisions = Object.entries(Decisions.Profiles);
	const VariantDecisions = Object.entries(Decisions.Variants);
	const AllDecisions = [...ProfileDecisions, ...VariantDecisions];
	const EffectiveDispatch = (Name, Decision) =>
		Decisions.Profiles[Name] !== undefined
			? Decision.RouteDispatch
			: (Decision.RouteDispatch ??
				Decisions.Profiles[Decision.Profile].RouteDispatch);

	Add(
		"profile-coverage",
		ProfileNames.every((Name) => Plan.Profiles[Name]) &&
			Object.keys(Plan.Profiles).length === ProfileNames.length,
		`${Object.keys(Plan.Profiles).length}/${ProfileNames.length} profile descriptors have a plan`,
	);

	Add(
		"profile-env-coverage",
		ProfileNames.every(
			(Name) => Values.ProfileEnvs[Name]?.env !== undefined,
		) &&
			Object.keys(Values.ProfileEnvs).every((Name) =>
				ProfileNames.includes(Name),
			),
		`${Object.keys(Values.ProfileEnvs).length} generated profile envs match ${ProfileNames.length} descriptors`,
	);

	const Invalid = AllDecisions.flatMap(([Name, Decision]) =>
		Decision.InvalidTiers.map((Each) => ({ Name, ...Each })),
	);
	Add(
		"tier-values-allowed",
		Invalid.length === 0,
		Invalid.length === 0
			? `${AllDecisions.length} decisions use only allowed tier values`
			: `invalid: ${Invalid
					.slice(0, 5)
					.map(
						(Each) =>
							`${Each.Name}:${Each.Capability}=${Each.Value}`,
					)
					.join(", ")}`,
	);

	const TableIdentity = [...Values.TierTable.Rows.entries()].every(
		([Capability, Row]) =>
			Row.Key === Capability &&
			Row.TypeCapability === Capability &&
			Row.Allowed.length > 0 &&
			Row.Allowed.includes(Row.Default),
	);
	Add(
		"tier-table-identity",
		TableIdentity,
		`${Values.TierTable.Rows.size} Tier.ts rows have Key=Capability=Type and a default inside the allowed union`,
	);

	const MissingCapabilityDefines = [];
	for (const [Name, Decision] of ProfileDecisions) {
		for (const Capability of Object.keys(Decision.Tiers)) {
			for (const Define of [
				`__LandTier_${Capability}__`,
				`import.meta.env.Tier${Capability}`,
			]) {
				if (typeof Decision.Defines[Define] !== "string") {
					MissingCapabilityDefines.push(`${Name}:${Define}`);
				}
			}
		}
	}
	Add(
		"capability-defines",
		MissingCapabilityDefines.length === 0,
		MissingCapabilityDefines.length === 0
			? `every profile emits __LandTier_<Capability>__ and import.meta.env.Tier<Capability> for all ${Object.keys(Decisions.Profiles[ProfileNames[0]].Tiers).length} capabilities`
			: `missing: ${MissingCapabilityDefines.slice(0, 5).join(", ")}`,
	);

	const BadVariantDefines = [];
	for (const [Name, Decision] of VariantDecisions) {
		const Base = Decisions.Profiles[Decision.Profile];
		const Planned = Plan.Variants[Name];
		const ExpectedTiers = { ...Base.Tiers };
		for (const [Capability, Value] of Object.entries(
			Graph.Overlays[Decision.Overlay]?.Tiers ?? {},
		)) {
			ExpectedTiers[Capability] = Value;
		}
		if (CanonicalJson(ExpectedTiers) !== CanonicalJson(Decision.Tiers)) {
			BadVariantDefines.push(`${Name}:tiers`);
		}
		for (const Capability of Object.keys(Planned?.ChangedTiers ?? {})) {
			const Literal = JSON.stringify(Decision.Tiers[Capability]);
			for (const Define of [
				`__LandTier_${Capability}__`,
				`import.meta.env.Tier${Capability}`,
			]) {
				if (Planned.Defines[Define] !== Literal) {
					BadVariantDefines.push(`${Name}:${Define}`);
				}
			}
		}
		if (
			CanonicalJson(Planned?.ChangedTiers ?? {}) !==
			CanonicalJson(
				Object.fromEntries(
					Object.entries(Decision.Tiers).filter(
						([Capability, Value]) =>
							Base.Tiers[Capability] !== Value,
					),
				),
			)
		) {
			BadVariantDefines.push(`${Name}:changed-tiers`);
		}
	}
	Add(
		"variant-defines",
		BadVariantDefines.length === 0,
		BadVariantDefines.length === 0
			? `${VariantDecisions.length} variants equal profile tiers + overlay delta and carry the changed tier defines`
			: `bad: ${BadVariantDefines.slice(0, 5).join(", ")}`,
	);

	const MissingShared = [];
	for (const [Name, Decision] of ProfileDecisions) {
		for (const Row of Values.DefineTable) {
			if (!(Row.Define in Decision.Defines)) {
				MissingShared.push(`${Name}:${Row.Define}`);
			}
		}
	}
	Add(
		"shared-define-vocabulary",
		MissingShared.length === 0 &&
			Values.DefineTable.length === 11,
		MissingShared.length === 0
			? `every decision carries all ${Values.DefineTable.length} Build::Define::Table rows`
			: `missing: ${MissingShared.slice(0, 5).join(", ")}`,
	);

	const BadLiterals = [];
	for (const [Name, Decision] of ProfileDecisions) {
		for (const [Define, Literal] of Object.entries(Decision.Defines)) {
			if (Literal === null) {
				if (!Decision.DynamicDefines.includes(Define)) {
					BadLiterals.push(`${Name}:${Define}=null`);
				}
				continue;
			}
			try {
				JSON.parse(Literal);
			} catch {
				BadLiterals.push(`${Name}:${Define}`);
			}
		}
	}
	Add(
		"define-literals-json",
		BadLiterals.length === 0,
		BadLiterals.length === 0
			? "every non-dynamic define is a JSON/JS literal"
			: `non-literal: ${BadLiterals.slice(0, 5).join(", ")}`,
	);

	const RequiredDispatch = [
		...Object.keys(Values.ChannelRoute.Tier),
		...Values.MountainOwnedRoutes,
	].sort();
	const MissingDispatch = [];
	const BadPins = [];
	for (const [Name, Decision] of AllDecisions) {
		const Dispatch = EffectiveDispatch(Name, Decision);
		for (const Prefix of RequiredDispatch) {
			if (typeof Dispatch[Prefix] !== "string") {
				MissingDispatch.push(`${Name}:${Prefix}`);
			}
		}
		for (const Prefix of Values.MountainOwnedRoutes) {
			if (Dispatch[Prefix] !== "Mountain") {
				BadPins.push(`${Name}:${Prefix}=${Dispatch[Prefix]}`);
			}
		}
	}
	Add(
		"dispatch-coverage",
		MissingDispatch.length === 0,
		MissingDispatch.length === 0
			? `${AllDecisions.length} decisions cover all ${RequiredDispatch.length} mapped + pinned prefixes`
			: `missing: ${MissingDispatch.slice(0, 5).join(", ")}`,
	);
	Add(
		"dispatch-pinned-mountain",
		BadPins.length === 0 && Values.MountainOwnedRoutes.length > 0,
		BadPins.length === 0
			? `${Values.MountainOwnedRoutes.join(", ")} pinned to Mountain in every decision`
			: `bad pins: ${BadPins.slice(0, 5).join(", ")}`,
	);

	const BadProjection = [];
	for (const [Name, Decision] of AllDecisions) {
		const Projected = JSON.parse(Decision.Defines["__LAND_ROUTE_TIER__"] ?? "{}");
		const Dispatch = EffectiveDispatch(Name, Decision);
		for (const [Prefix, Capability] of Object.entries(
			Values.ChannelRoute.Tier,
		)) {
			const Expected = Decision.Tiers[Capability] ?? "Mountain";
			if (
				Decisions.Profiles[Name] !== undefined &&
				Projected[Prefix] !== Expected
			) {
				BadProjection.push(`${Name}:${Prefix}`);
			}
			if (
				!Values.MountainOwnedRoutes.includes(Prefix) &&
				Dispatch[Prefix] !== Expected
			) {
				BadProjection.push(`${Name}:${Prefix}:dispatch`);
			}
		}
		if (Decisions.Profiles[Name] !== undefined) {
			const Prefixes = JSON.parse(
				Decision.Defines["__LAND_ROUTE_PREFIXES__"] ?? "[]",
			);
			if (
				CanonicalJson(Prefixes) !== CanonicalJson(Values.ChannelPrefixes)
			) {
				BadProjection.push(`${Name}:prefixes`);
			}
		}
	}
	Add(
		"route-projection",
		BadProjection.length === 0,
		BadProjection.length === 0
			? "__LAND_ROUTE_TIER__ and __LAND_ROUTE_DISPATCH__ equal the capability projection (pins override dispatch only)"
			: `mismatch: ${BadProjection.slice(0, 5).join(", ")}`,
	);

	const HostIssues = [];
	const EmbeddedCounts = { true: 0, false: 0 };
	for (const [Name, Decision] of ProfileDecisions) {
		const Env = Values.ProfileEnvs[Name]?.env ?? {};
		const EmbeddedPreset = ["Embedded", "Minimal"].includes(
			Env["LandPreset"] ?? Decision.Descriptor.Preset,
		);
		const Product = Env["Product"] ?? Decision.Descriptor.Product ?? "";
		const SchemeAssets = Decision.Tiers["SchemeAssets"] ?? "Embedded";
		const ExpectedHost =
			Product === "Server"
				? "Tauri-Server"
				: SchemeAssets === "FileSystem" && !EmbeddedPreset
					? "Tauri"
					: "Tauri-Embed";
		const ExpectedEmbedded =
			ExpectedHost === "Tauri-Embed" ||
			(ExpectedHost === "Tauri" && EmbeddedPreset);
		if (
			Decision.Host !== ExpectedHost ||
			Decision.EmbeddedAssets !== ExpectedEmbedded
		) {
			HostIssues.push(`${Name}:${Decision.Host}/${ExpectedHost}`);
		}
		EmbeddedCounts[String(Decision.EmbeddedAssets)]++;
	}
	Add(
		"host-embedded-derivation",
		HostIssues.length === 0 &&
			EmbeddedCounts["true"] > 0 &&
			EmbeddedCounts["false"] > 0,
		HostIssues.length === 0
			? `${EmbeddedCounts["true"]} profiles embed the frontend (host Tauri-Embed or forced by the Embedded/Minimal preset), ${EmbeddedCounts["false"]} do not (Tauri-Server or FileSystem Tauri)`
			: `mismatch: ${HostIssues.slice(0, 5).join(", ")}`,
	);

	const SummaryIssues = [];
	const AssetsSummary = Plan.Summary.ProfileAssets ?? {};
	const IpcSummary = Plan.Summary.ProfileIpcTiers ?? {};
	if (
		CanonicalJson(Object.keys(AssetsSummary).sort()) !==
		CanonicalJson(ProfileNames)
	) {
		SummaryIssues.push("profile-assets-keys");
	}
	if (
		CanonicalJson(Object.keys(IpcSummary).sort()) !==
		CanonicalJson(ProfileNames)
	) {
		SummaryIssues.push("profile-ipc-keys");
	}
	for (const [Name, Decision] of ProfileDecisions) {
		const ExpectedAssets = {
			EmbeddedAssets: Decision.EmbeddedAssets,
			SchemeAssets: Decision.Tiers["SchemeAssets"] ?? "Embedded",
		};
		if (CanonicalJson(AssetsSummary[Name]) !== CanonicalJson(ExpectedAssets)) {
			SummaryIssues.push(`${Name}:assets`);
		}
		const ExpectedIpc = {
			Tiers: [
				...new Set([
					...Object.values(Decision.RouteDispatch),
					Decision.Tiers["IPC"] ?? "Mountain",
				]),
			].sort(),
			Prefixes: Object.keys(Decision.RouteDispatch).sort(),
			ReachableRoutePrefixes: Object.keys(Decision.RouteDispatch)
				.filter((Prefix) =>
					["Mountain", "Node", "NodeDeferred", "WebSocket"].includes(
						Decision.RouteDispatch[Prefix],
					),
				)
				.sort(),
		};
		if (CanonicalJson(IpcSummary[Name]) !== CanonicalJson(ExpectedIpc)) {
			SummaryIssues.push(`${Name}:ipc`);
		}
	}
	Add(
		"summary-profile-tables",
		SummaryIssues.length === 0,
		SummaryIssues.length === 0
			? `Summary.ProfileAssets and Summary.ProfileIpcTiers cover all ${ProfileNames.length} profiles and equal the profile decisions`
			: `mismatch: ${SummaryIssues.slice(0, 5).join(", ")}`,
	);

	const ExpectedVariants = ProfileNames.flatMap((Name) =>
		Graph.TierChangingOverlays.map((Overlay) => `${Name}+${Overlay}`),
	);
	const MissingVariants = ExpectedVariants.filter(
		(Key) => !Decisions.Variants[Key],
	);
	Add(
		"variant-overlay-coverage",
		MissingVariants.length === 0 && Graph.TierChangingOverlays.length > 0,
		MissingVariants.length === 0
			? `${ExpectedVariants.length} profile x overlay variants (${Graph.TierChangingOverlays.join(", ")})`
			: `missing: ${MissingVariants.slice(0, 5).join(", ")}`,
	);

	const FactIds = new Set(Graph.Facts.ServiceIds);
	const BadCandidates = [];
	for (const Decision of Object.values(Decisions.Profiles)) {
		for (const Candidate of Decision.PruneCandidates ?? []) {
			if (!FactIds.has(Candidate.id)) {
				BadCandidates.push(Candidate.id);
			}
		}
	}
	for (const Candidate of Plan.Services?.Unused ?? []) {
		if (!FactIds.has(Candidate.id)) BadCandidates.push(Candidate.id);
	}
	Add(
		"prune-candidates-are-facts",
		BadCandidates.length === 0,
		BadCandidates.length === 0
			? `${Plan.Services?.Unused?.length ?? 0} prune candidates are service facts`
			: `unknown: ${[...new Set(BadCandidates)].slice(0, 5).join(", ")}`,
	);

	const MissingWitness = Plan.Services?.MissingWitnessModules ?? [];
	Add(
		"witness-modules-audited",
		true,
		MissingWitness.length === 0
			? `${Plan.Services?.DisabledModules?.length ?? 0} Disable::Witness modules exist in the vendored editor source`
			: `stale Disable::Witness entries (differential evidence only, outside this plan): ${MissingWitness.join(", ")}`,
	);

	Add(
		"service-graph-health",
		Services?.Error
			? false
			: Services?.Result
				? Services.Result.Ok
				: true,
		Services?.Error
			? `ServiceGraph unavailable: ${Services.Error.split("\n")[0]}`
			: Services?.Result
				? `${Services.Result.Ok ? "PASS" : "FAIL"} (${Services.Result.Errors.length} errors, ${Services.Result.WarningCount} warnings, ${Services.Result.Unused.length} zero-dependent services)`
				: "service graph skipped (--NoServices)",
	);

	return Invariants;
}

/** Stage 6 (`emit`): the generated static dispatch helper for Wind/Sky. */
export function RenderRouteDispatch(Values, Digests) {
	const Short = (Path) => (Digests[Path] ?? "").slice(0, 12);
	const Pins = Values.MountainOwnedRoutes;
	return [
		"// Generated by Script/KnowledgeDce.mjs from the static channel route mirror; do not edit.",
		`// Sources: ChannelRouteMap.ts=${Short(ChannelRouteMapSource)} Channel.ts=${Short(ChannelRegistrySource)} _IsMountainOwnedRoute.ts=${Short(MountainOwnedSource)}`,
		"//",
		"// ## Contract",
		"//",
		"// - `MountainOwnedRoutes` is the sorted list of prefixes pinned to `Mountain`",
		"//   regardless of the configured capability tier (mirrors `_IsMountainOwnedRoute.ts`).",
		"// - `RouteDispatchOf(Tiers)` returns the partial prefix -> tier dispatch table:",
		"//   every `ChannelRouteTier` prefix projected through `Tiers[Capability] ?? \"Mountain\"`,",
		"//   then every pinned prefix forced to `\"Mountain\"`. Prefixes absent from the table",
		"//   fall back to `Tiers[\"IPC\"] ?? \"Mountain\"` at the lookup site.",
		"//",
		"// Because: Sky's define block and the knowledge DCE machine share one projection,",
		"// so `__LAND_ROUTE_DISPATCH__` and the plan's `RouteDispatch` cannot drift.",
		"",
		'import { ChannelRouteTier } from "../../../../IPC/ChannelRouteMap.js";',
		"",
		"/** Prefixes pinned to Mountain regardless of their configured capability tier. */",
		"export const MountainOwnedRoutes: readonly string[] = [",
		...Pins.map((Prefix) => `\t${JSON.stringify(Prefix)},`),
		"];",
		"",
		"/** Build the complete prefix -> tier dispatch table for one resolved tier set. */",
		"export const RouteDispatchOf = (",
		"\tTiers: Readonly<Record<string, string>>,",
		"): Readonly<Record<string, string>> => {",
		"\tconst Dispatch: Record<string, string> = {};",
		"",
		"\tfor (const [Prefix, Capability] of Object.entries(ChannelRouteTier)) {",
		'\t\tDispatch[Prefix] = Tiers[Capability] ?? "Mountain";',
		"\t}",
		"",
		"\tfor (const Prefix of MountainOwnedRoutes) {",
		'\t\tDispatch[Prefix] = "Mountain";',
		"\t}",
		"",
		"\treturn Dispatch;",
		"};",
		"",
	].join("\n");
}

/** Read the previous content-addressed state, if any. */
export function ReadState(Root) {
	const Path = join(Root, ...ArtifactDirectory.split("/"), "State.json");
	if (!existsSync(Path)) return null;
	try {
		return JSON.parse(readFileSync(Path, "utf8"));
	} catch {
		return null;
	}
}

/** Write `Text` only when the on-disk bytes differ; returns `true` when written. */
function WriteIfChanged(Path, Text) {
	if (existsSync(Path) && readFileSync(Path, "utf8") === Text) return false;
	mkdirSync(dirname(Path), { recursive: true });
	writeFileSync(Path, Text, "utf8");
	return true;
}

/**
 * Run the whole machine.
 *
 * Options: `{ Write?: boolean (default true), Services?: boolean (default true) }`.
 * Returns `{ Plan, Certificate, State, Texts, Digests, Invariants, Ok, Stages }`.
 */
export async function Run(Root, Options = {}) {
	const Write = Options.Write !== false;
	const UseServices = Options.Services !== false;
	const Previous = ReadState(Root);

	const Ingested = Ingest(Root);
	const IngestDigest = Sha256(CanonicalJson(Ingested.Digests));
	const IngestKey = Sha256(
		CanonicalJson([MachineVersion, "ingest", IngestDigest]),
	);

	const Graph = BuildKnowledge(Ingested.Values);
	const GraphDigest = Sha256(CanonicalJson(Graph));
	const GraphKey = Sha256(
		CanonicalJson([MachineVersion, "knowledge", IngestKey, GraphDigest]),
	);

	const Decisions = DecideProfiles(Graph, Ingested.Values);
	const DecisionView = {
		Profiles: Object.fromEntries(
			Object.entries(Decisions.Profiles).map(([Name, Decision]) => [
				Name,
				{
					Tiers: Decision.Tiers,
					Defines: Decision.Defines,
					DynamicDefines: Decision.DynamicDefines,
					RouteDispatch: Decision.RouteDispatch,
					DeadBranches: Decision.DeadBranches,
					ReachableSides: Decision.ReachableSides,
				},
			]),
		),
		Variants: Object.fromEntries(
			Object.entries(Decisions.Variants).map(([Name, Decision]) => [
				Name,
				{
					Tiers: Decision.Tiers,
					Defines: Decision.Defines,
					DynamicDefines: Decision.DynamicDefines,
					RouteDispatch: Decision.RouteDispatch,
					DeadBranches: Decision.DeadBranches,
				},
			]),
		),
		OverlayNames: Decisions.OverlayNames,
	};
	const DecisionsDigest = Sha256(CanonicalJson(DecisionView));
	const DecisionsKey = Sha256(
		CanonicalJson([
			MachineVersion,
			"decide",
			GraphKey,
			DecisionsDigest,
		]),
	);

	const Services = UseServices
		? await AnalyzeServices(Root, Ingested, Decisions, Previous)
		: null;
	const ServicesDigest = Services
		? Sha256(
				CanonicalJson({
					Result: Services.Result,
					Error: Services.Error ?? null,
				}),
			)
		: "skipped";
	const ServicesKey = Services
		? Services.Key
		: Sha256(CanonicalJson([MachineVersion, "services", "skipped"]));

	const Plan = BuildPlan(Graph, Decisions, Services);
	const PlanText = CompactJson(Plan);
	const PlanDigest = Sha256(PlanText);
	const PlanKey = Sha256(
		CanonicalJson([
			MachineVersion,
			"plan",
			DecisionsKey,
			ServicesKey,
			PlanDigest,
		]),
	);

	const ValuesWithRoot = { ...Ingested.Values, ProjectRoot: Root };
	const Invariants = ValidatePlan(
		Graph,
		Decisions,
		Plan,
		ValuesWithRoot,
		Services,
	);

	const Stages = [
		{ Name: "ingest", Key: IngestKey, Digest: IngestDigest },
		{ Name: "knowledge", Key: GraphKey, Digest: GraphDigest },
		{ Name: "decide", Key: DecisionsKey, Digest: DecisionsDigest },
		{ Name: "services", Key: ServicesKey, Digest: ServicesDigest },
		{ Name: "plan", Key: PlanKey, Digest: PlanDigest },
	];

	const Certificate = {
		Version: MachineVersion,
		Inputs: Ingested.Digests,
		Stages,
		PlanDigest,
		Invariants,
		Counts: {
			Profiles: Plan.Summary.Profiles,
			Variants: Plan.Summary.Variants,
			Capabilities: Plan.Summary.Capabilities,
			TierExtras: Plan.Summary.TierExtras,
			SharedDefines: Plan.Summary.SharedDefines,
			DefinesPerProfile: Plan.Summary.DefinesPerProfile,
			RoutePrefixes: Plan.Summary.RoutePrefixes,
			PinnedPrefixes: Plan.Summary.PinnedPrefixes,
			PruneCandidates: Plan.Services?.Unused?.length ?? 0,
			DisabledModules: Plan.Services?.DisabledModules?.length ?? 0,
			DeadBranchProfiles: Plan.Summary.DeadBranchProfiles,
			DeadBranchVariants: Plan.Summary.DeadBranchVariants,
		},
	};
	const CertificateText = PrettyJson(Certificate);
	const CertificateDigest = Sha256(CertificateText);

	const State = {
		Version: MachineVersion,
		Stages: Stages.map(({ Name, Key, Digest }) => ({
			Name,
			Key,
			Digest,
		})),
		PlanDigest,
		CertificateDigest,
		Services: Services
			? { Key: Services.Key, Result: Services.Result ?? null }
			: null,
	};
	const StateText = PrettyJson(State);
	const RouteDispatchText = RenderRouteDispatch(
		Ingested.Values,
		Ingested.Digests,
	);

	const ArtifactRoot = join(Root, ...ArtifactDirectory.split("/"));
	const Texts = {
		Plan: PlanText,
		Certificate: CertificateText,
		State: StateText,
		RouteDispatch: RouteDispatchText,
	};
	const Paths = {
		Plan: join(ArtifactRoot, "Plan.json"),
		Certificate: join(ArtifactRoot, "Certificate.json"),
		State: join(ArtifactRoot, "State.json"),
		RouteDispatch: join(Root, ...RouteDispatchGenerated.split("/")),
	};

	const Written = {};
	if (Write) {
		Written.Plan = WriteIfChanged(Paths.Plan, PlanText);
		Written.Certificate = WriteIfChanged(Paths.Certificate, CertificateText);
		Written.RouteDispatch = WriteIfChanged(
			Paths.RouteDispatch,
			RouteDispatchText,
		);
		Written.State = WriteIfChanged(Paths.State, StateText);
	}

	const Ok = Invariants.every((Each) => Each.Ok);
	return {
		Root,
		Ok,
		Plan,
		Certificate,
		State,
		Texts,
		Paths,
		Written,
		Invariants,
		Stages,
		Services,
		Decisions,
		Graph,
		Ingested,
	};
}

/**
 * Freshness check: recompute in memory and compare against the on-disk
 * artefacts + state. Returns `{ Fresh, Problems }`.
 */
export function CheckFreshness(Root, RunResult) {
	const Problems = [];
	const ArtifactRoot = join(Root, ...ArtifactDirectory.split("/"));
	const Read = (Path, Label) => {
		if (!existsSync(Path)) {
			Problems.push(`${Label} is missing`);
			return null;
		}
		return readFileSync(Path, "utf8");
	};

	const PlanText = Read(join(ArtifactRoot, "Plan.json"), "Plan.json");
	if (PlanText !== null && Sha256(PlanText) !== RunResult.State.PlanDigest) {
		Problems.push(
			"Plan.json is stale: its digest does not match the recomputed plan",
		);
	}

	const CertificateText = Read(
		join(ArtifactRoot, "Certificate.json"),
		"Certificate.json",
	);
	if (
		CertificateText !== null &&
		Sha256(CertificateText) !== RunResult.State.CertificateDigest
	) {
		Problems.push(
			"Certificate.json is stale: its digest does not match the recomputed certificate",
		);
	}

	const State = ReadState(Root);
	if (State === null) {
		Problems.push("State.json is missing or unreadable");
	} else {
		if (State.PlanDigest !== RunResult.State.PlanDigest) {
			Problems.push("State.json PlanDigest does not match the recomputed plan");
		}
		if (State.CertificateDigest !== RunResult.State.CertificateDigest) {
			Problems.push(
				"State.json CertificateDigest does not match the recomputed certificate",
			);
		}
		for (const Stage of RunResult.State.Stages) {
			const Recorded = (State.Stages ?? []).find(
				(Each) => Each.Name === Stage.Name,
			);
			if (!Recorded || Recorded.Key !== Stage.Key) {
				Problems.push(
					`stage '${Stage.Name}' is stale: recorded key ${Recorded?.Key ?? "<none>"} != recomputed ${Stage.Key}`,
				);
			}
		}
	}

	const RoutePath = join(Root, ...RouteDispatchGenerated.split("/"));
	const RouteText = Read(RoutePath, RouteDispatchGenerated);
	if (RouteText !== null && RouteText !== RunResult.Texts.RouteDispatch) {
		Problems.push(
			`${RouteDispatchGenerated} is stale: it does not match the generated helper`,
		);
	}

	return { Fresh: Problems.length === 0, Problems };
}

/** Absolute Land root derived from this module's location. */
export function DefaultRoot() {
	return join(dirname(fileURLToPath(import.meta.url)), "..");
}
