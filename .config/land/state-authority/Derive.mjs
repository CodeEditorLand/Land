/**
 * # Land/.config/land/state-authority/Derive.mjs: derives the state-authority matrix from source facts.
 *
 * ## Contract
 *
 * - `DeriveStateAuthority(Root) -> Matrix`: reads the checked-in upstream service
 *   facts (`Element/Sky/Model/Services.json`), Cocoon's MainThread ownership
 *   policy, Sky's bridge gates/channel registrations and `InstallSkyBridge`'s
 *   DOM mirror table, then returns the `Land.StateAuthority/1` matrix.
 * - Every domain row carries its authority, upstream service fact, Cocoon
 *   ownership fact (when one exists), Sky projections with the derived gate
 *   expression, and the mirrors that are deleted/gated/pending/report-only.
 * - Throws when a required source file or upstream fact set is missing so a
 *   rename cannot silently produce an empty matrix.
 *
 * ## Limits
 *
 * - Static source inspection only; it does not run the workbench, Mountain or
 *   Cocoon. Report-only rows name known duplicated caches/registries whose
 *   authority split is not yet settled by a single source fact.
 */

import fs from "node:fs";
import path from "node:path";
import { createHash } from "node:crypto";

const Sha256 = (Text) => createHash("sha256").update(Text).digest("hex");

const Escape = (Text) => Text.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");

/** Read one repository-relative source; throw when it is missing. */
const ReadSource = (Root, RelativePath) => {
	const Absolute = path.join(Root, RelativePath);

	for (let Attempt = 0; Attempt < 5; Attempt += 1) {
		try {
			return fs.readFileSync(Absolute, "utf8");
		} catch (Error) {
			if (Error?.code !== "EBUSY" && Error?.code !== "EPERM") {
				if (Error?.code === "ENOENT") {
					throw new Error(`state-authority: missing source ${RelativePath}`);
				}

				throw Error;
			}

			// Another lane may be replacing the file on Windows; retry briefly.
			Atomics.wait(new Int32Array(new SharedArrayBuffer(4)), 0, 0, 100);
		}
	}

	throw new Error(`state-authority: source stayed locked ${RelativePath}`);
};

/** Derive `const <Symbol> = <Expression>;` from one source, or null. */
const DeriveConstant = (Source, Symbol) => {
	const Match = Source.match(
		new RegExp(`const\\s+${Escape(Symbol)}\\s*=\\s*([^;]+);`),
	);

	return Match ? Match[1].trim() : null;
};

/** Derive every `Register("<literal>" | SkyEvent.Name, ...)` channel in one source. */
const DeriveChannels = (Source) => {
	const Channels = [];

	for (const Match of Source.matchAll(
		/Register\(\s*(?:"(sky:\/\/[^"]+)"|SkyEvent\.([A-Za-z0-9_]+))/g,
	)) {
		Channels.push(Match[1] ?? `SkyEvent.${Match[2]}`);
	}

	return Channels;
};

/** Derive one `const <Name>: ReadonlySet<string> = new Set([...]);` string set. */
const DeriveStringSet = (Source, Name, RelativePath) => {
	const Start = Source.indexOf(`const ${Name}`);

	if (Start === -1) {
		throw new Error(`state-authority: missing ${Name} in ${RelativePath}`);
	}

	const Open = Source.indexOf("new Set([", Start);

	const Close = Source.indexOf("]);", Open);

	if (Open === -1 || Close === -1) {
		throw new Error(`state-authority: malformed ${Name} in ${RelativePath}`);
	}

	return Array.from(
		Source.slice(Open, Close).matchAll(/"([^"]+)"/g),
		(Match) => Match[1],
	);
};

/** Derive the `DOMMirrorChannels` `SkyEvent.X -> "cel:*"` table. */
const DeriveDomMirrors = (Source) => {
	const Start = Source.indexOf("const DOMMirrorChannels");

	if (Start === -1) {
		throw new Error("state-authority: missing DOMMirrorChannels");
	}

	const Open = Source.indexOf("{", Start);

	const Close = Source.indexOf("};", Open);

	const Table = {};

	for (const Match of Source.slice(Open, Close).matchAll(
		/\[SkyEvent\.([A-Za-z0-9_]+)\]\s*:\s*"([^"]+)"/g,
	)) {
		Table[Match[1]] = Match[2];
	}

	return Table;
};

/** Derive the upstream service facts for the named `__CEL_SERVICES__` bag keys. */
const DeriveServiceFacts = (Model, Keys, RelativePath) => {
	const Bag = (Model.Interfaces ?? []).find((Entry) => Entry.Kind === "Bag");

	if (!Bag || !Array.isArray(Bag.BagKeys)) {
		throw new Error(`state-authority: no service bag in ${RelativePath}`);
	}

	return Keys.map((Key) => {
		const Entry = Bag.BagKeys.find((Candidate) => Candidate.Name === Key);

		return {
			BagKey: Key,
			Present: Boolean(Entry),

			Upstream: Entry?.Fact
				? {
						Table: Entry.Fact.Table,

						ID: Entry.Fact.ID,

						Symbol: Entry.Fact.Symbol,

						Module: Entry.Fact.Module,

						Line: Entry.Fact.Line,

						SourceSHA256: Entry.Fact.SourceSHA256,
					}
				: null,
		};
	});
};

/**
 * Derive the state-authority matrix from the current repository sources.
 * @param {string} Root Absolute path to the Land repository root.
 */
export const DeriveStateAuthority = (Root) => {
	const ServicesPath = "Element/Sky/Model/Services.json";

	const Services = JSON.parse(ReadSource(Root, ServicesPath));

	const CocoonPolicyPath =
		"Element/Cocoon/Source/Protocol/Ownership/MainThreadOwnership.ts";

	const CocoonPolicy = ReadSource(Root, CocoonPolicyPath);

	const BridgeDirectory = "Element/Sky/Source/Function/Sky/Bridge";

	const BridgeFile = (Name) => `${BridgeDirectory}/${Name}`;

	const SkyBridgePath = `${BridgeDirectory}/Function/InstallSkyBridge.ts`;

	const SkyBridge = ReadSource(Root, SkyBridgePath);

	const DomMirrors = DeriveDomMirrors(SkyBridge);

	const SkyEventPath = "Element/Wind/Source/IPC/SkyEvent.ts";

	const SkyEventSource = ReadSource(Root, SkyEventPath);

	const EventNameByChannel = Object.fromEntries(
		Array.from(
			SkyEventSource.matchAll(/([A-Za-z0-9_]+):\s*"(sky:\/\/[^"]+)"/g),
			(Match) => [Match[2], Match[1]],
		),
	);

	const Statusbar = ReadSource(Root, BridgeFile("InstallStatusbar.ts"));

	const Diagnostics = ReadSource(Root, BridgeFile("InstallDiagnostics.ts"));

	const Scm = ReadSource(Root, BridgeFile("InstallSCM.ts"));

	const Decorations = ReadSource(
		Root,
		BridgeFile("InstallTasksAndDecorations.ts"),
	);

	const Terminal = ReadSource(
		Root,
		BridgeFile("InstallProgressTerminalWorkSpace.ts"),
	);

	const LanguageFeatures = ReadSource(
		Root,
		BridgeFile("InstallLanguageFeatures.ts"),
	);

	const InlineCompletions = ReadSource(
		Root,
		BridgeFile("InstallInlineCompletions.ts"),
	);

	const CocoonFacts = {
		Language: DeriveStringSet(
			CocoonPolicy,
			"StockRendererLanguageMethods",
			CocoonPolicyPath,
		),

		Diagnostics: DeriveStringSet(
			CocoonPolicy,
			"StockRendererDiagnosticsMethods",
			CocoonPolicyPath,
		),

		Decorations: DeriveStringSet(
			CocoonPolicy,
			"StockRendererDecorationsMethods",
			CocoonPolicyPath,
		),
	};

	const HasCocoonPolicy = (Name, Methods) => {
		const Start = CocoonPolicy.indexOf(`const ${Name}`);

		const End = Start === -1 ? -1 : CocoonPolicy.indexOf("]);", Start);

		return {
			Source: CocoonPolicyPath,

			Set: Name,

			Methods: Methods.length,

			MethodNames: Methods,

			Present:
				Start !== -1 &&
				End !== -1 &&
				CocoonPolicy.slice(Start, End).includes("StockRenderer"),
		};
	};

	/** Gate expression and presence for one Sky bridge source. */
	const Gate = (Source, Symbol) => {
		const Expression = DeriveConstant(Source, Symbol);

		return {
			Symbol,

			Expression,

			Present: Expression !== null,

			NativeRPC:
				Expression !== null &&
				(Expression === "IsNativeExtensionHostRPC()" ||
					Expression === "true"),
		};
	};

	const StatusbarEntryChannels = [
		"sky://statusbar/update",

		"sky://statusbar/set-entry",

		"sky://statusbar/dispose",

		"sky://statusbar/dispose-entry",
	];

	/** Match a channel written either as its literal or as `SkyEvent.<Name>`. */
	const ChannelPattern = (Channel) => {
		const Name = EventNameByChannel[Channel];

		const Alternatives = [`"${Escape(Channel)}"`];

		if (Name) Alternatives.push(`SkyEvent\\.${Name}`);

		return Alternatives.join("|");
	};

	const StatusbarNoOpRegistrations = StatusbarEntryChannels.every((Channel) =>
		new RegExp(
			`Register\\(\\s*(?:${ChannelPattern(Channel)})\\s*,\\s*IgnoreOwnedEntry\\s*\\)`,
		).test(Statusbar),
	);

	const StatusbarRemovedSymbols = [
		"StatusbarAccessors",

		"StatusbarGate",

		"ApplyEntry",

		"BuildEntry",

		"NormalizeColor",

		"AlignmentToNumber",

		"SetOrUpdateEntry =",
	];

	const StatusbarDeleted = StatusbarRemovedSymbols.map((Symbol) => ({
		Symbol,

		Absent: !Statusbar.includes(Symbol),
	}));

	const DiagnosticTaskOwner = DeriveConstant(
		Diagnostics,
		"IsMountainTaskOwner",
	);

	const DiagnosticGate = Gate(
		Diagnostics,
		"NativeExtensionHostOwnsDiagnostics",
	);

	const DomMirrorFor = (Channel) => {
		const Key = Channel.startsWith("SkyEvent.")
			? Channel.slice("SkyEvent.".length)
			: EventNameByChannel[Channel] ?? null;

		return Key && DomMirrors[Key] ? DomMirrors[Key] : null;
	};

	const DomMirrorsFor = (Channels) =>
		Channels.map((Channel) => ({
			Channel,

			DomEvent: DomMirrorFor(Channel),
		}));

	const LanguageGate = Gate(SkyBridge, "NativeExtensionHostOwnsLanguageFeatures");

	const InlineGate = Gate(SkyBridge, "NativeExtensionHostOwnsInlineCompletions");

	const LanguageInstallSites = [
		{
			Path: BridgeFile("InstallLanguageFeatures.ts"),

			Symbol: "InstallLanguageFeatures",

			NativeGatePresent: /IsNativeExtensionHostRPC/.test(LanguageFeatures),
		},

		{
			Path: BridgeFile("InstallInlineCompletions.ts"),

			Symbol: "InstallInlineCompletions",

			NativeGatePresent: /IsNativeExtensionHostRPC/.test(InlineCompletions),
		},
	];

	const Domains = [
		{
			Domain: "statusbar.entries",

			Authority: "stock-renderer:MainThreadStatusBar (native RPC)",

			Services: DeriveServiceFacts(Services, ["Statusbar"], ServicesPath),

			CocoonOwnership: null,

			Projections: [
				{
					Component: "Sky",

					Path: BridgeFile("InstallStatusbar.ts"),

					Role: "message-only IStatusbarService projection plus no-op entry handlers for the cel:statusbar:* DOM diagnostic relay",

					Gate: { Symbol: "IgnoreOwnedEntry", Expression: "no-op", Present: StatusbarNoOpRegistrations, NativeRPC: true },
				},
			],

			Channels: DeriveChannels(Statusbar),

			DomMirrors: DomMirrorsFor(DeriveChannels(Statusbar)),

			RemovedSymbols: StatusbarDeleted,

			Mirrors: [
				{ Path: BridgeFile("InstallStatusbar.ts"), Symbol: "StatusbarAccessors map", Status: "deleted" },

				{ Path: BridgeFile("InstallStatusbar.ts"), Symbol: "StatusbarGate readiness gate", Status: "deleted" },

				{ Path: BridgeFile("InstallStatusbar.ts"), Symbol: "BuildEntry/NormalizeColor/AlignmentToNumber/ApplyEntry/DisposeEntry", Status: "deleted" },

				{ Path: BridgeFile("InstallStatusbar.ts"), Symbol: "SetOrUpdateEntry entry write", Status: "deleted (explicit no-op)" },
			],
		},

		{
			Domain: "scm.repositories",

			Authority: "stock-renderer:MainThreadSCM (native RPC)",

			Services: DeriveServiceFacts(Services, ["SCM"], ServicesPath),

			CocoonOwnership: null,

			Projections: [
				{
					Component: "Sky",

					Path: BridgeFile("InstallSCM.ts"),

					Role: "diagnostic cel:scm:* DOM relay only; ISCMService provider registration is disabled",

					Gate: Gate(Scm, "NativeSCMProviderOwnsRepository"),
				},
			],

			Channels: DeriveChannels(Scm),

			DomMirrors: DomMirrorsFor(DeriveChannels(Scm)),

			Mirrors: [
				{ Path: BridgeFile("InstallSCM.ts"), Symbol: "ISCMService.registerSCMProvider shim", Status: "disabled (NativeSCMProviderOwnsRepository = true; dead body retained)" },

				{ Path: BridgeFile("InstallSCM.ts"), Symbol: "SCMShimRegistry/SCMShimByHandle/SCMShimByRepository maps", Status: "unreachable while gate is true; candidate for later deletion" },
			],
		},

		{
			Domain: "scm.quickDiff",

			Authority: "stock-renderer:MainThreadQuickDiff (native RPC)",

			Services: DeriveServiceFacts(Services, ["QuickDiff"], ServicesPath),

			CocoonOwnership: null,

			Projections: [
				{
					Component: "Sky",

					Path: BridgeFile("InstallSCM.ts"),

					Role: "cel:scm:quickDiff:* DOM relay; IQuickDiffService registration skipped under native RPC",

					Gate: Gate(Scm, "NativeExtensionHostOwnsQuickDiff"),
				},
			],

			Channels: [],

			DomMirrors: [],

			Mirrors: [
				{ Path: BridgeFile("InstallSCM.ts"), Symbol: "IQuickDiffService.addQuickDiffProvider registration (primary/secondary/contributed)", Status: "gated by NativeExtensionHostOwnsQuickDiff" },
			],
		},

		{
			Domain: "diagnostics.markers",

			Authority: "stock-renderer:MainThreadDiagnostics for ext-host owners (native RPC); Mountain-native task owners ($) retained",

			Services: DeriveServiceFacts(Services, ["Markers"], ServicesPath),

			CocoonOwnership: HasCocoonPolicy(
				"StockRendererDiagnosticsMethods",
				CocoonFacts.Diagnostics,
			),

			Projections: [
				{
					Component: "Sky",

					Path: BridgeFile("InstallDiagnostics.ts"),

					Role: "Mountain-origin IMarkerService projection; ext-host-shaped owners skipped under native RPC; $-prefixed task owners still mirrored",

					Gate: DiagnosticGate,

					TaskOwnerPredicate: DiagnosticTaskOwner,
				},
			],

			Channels: DeriveChannels(Diagnostics),

			DomMirrors: DomMirrorsFor(DeriveChannels(Diagnostics)),

			Mirrors: [
				{ Path: BridgeFile("InstallDiagnostics.ts"), Symbol: "Markers.changeOne mirror for ext-host owners", Status: "disabled when NativeExtensionHostOwnsDiagnostics and owner is not $-prefixed" },
			],
		},

		{
			Domain: "decorations.providers",

			Authority: "stock-renderer:MainThreadDecorations (native RPC)",

			Services: DeriveServiceFacts(Services, ["Decorations"], ServicesPath),

			CocoonOwnership: HasCocoonPolicy(
				"StockRendererDecorationsMethods",
				CocoonFacts.Decorations,
			),

			Projections: [
				{
					Component: "Sky",

					Path: BridgeFile("InstallTasksAndDecorations.ts"),

					Role: "task/decoration/output DOM relays; IDecorationsService provider registration skipped under native RPC",

					Gate: Gate(Decorations, "NativeExtensionHostOwnsDecorations"),
				},
			],

			Channels: [],

			DomMirrors: [],

			Mirrors: [
				{ Path: BridgeFile("InstallTasksAndDecorations.ts"), Symbol: "IDecorationsService.registerDecorationsProvider provider", Status: "gated by NativeExtensionHostOwnsDecorations (yielded by earlier Sky lane)" },
			],
		},

		{
			Domain: "language.providers",

			Authority: "stock-renderer:MainThreadLanguageFeatures (native RPC)",

			Services: DeriveServiceFacts(Services, ["LanguageFeatures"], ServicesPath),

			CocoonOwnership: HasCocoonPolicy(
				"StockRendererLanguageMethods",
				CocoonFacts.Language,
			),

			Projections: [
				{
					Component: "Sky",

					Path: BridgeFile("InstallLanguageFeatures.ts"),

					Role: "wildcard Monaco language-feature providers; no native-ownership gate yet",

					Gate: LanguageGate,
				},

				{
					Component: "Sky",

					Path: BridgeFile("InstallInlineCompletions.ts"),

					Role: "wildcard inline-completions provider; no native-ownership gate yet",

					Gate: InlineGate,
				},
			],

			Channels: [],

			DomMirrors: [],

			InstallSites: LanguageInstallSites,

			Mirrors: [
				{ Path: BridgeFile("InstallLanguageFeatures.ts"), Symbol: "wildcard ILanguageFeaturesService provider registrations", Status: "pending native-RPC gate" },

				{ Path: BridgeFile("InstallInlineCompletions.ts"), Symbol: "wildcard inline-completions provider registration", Status: "pending native-RPC gate" },
			],
		},

		{
			Domain: "terminal.state",

			Authority: "stock-renderer:MainThreadTerminalService (native RPC)",

			Services: DeriveServiceFacts(Services, ["Terminal"], ServicesPath),

			CocoonOwnership: null,

			Projections: [
				{
					Component: "Sky",

					Path: BridgeFile("InstallProgressTerminalWorkSpace.ts"),

					Role: "DOM terminal relays; ext-host terminal ownership yielded to stock terminal bridge",

					Gate: Gate(Terminal, "NativeTerminalStockOwnsExtHost"),
				},
			],

			Channels: [],

			DomMirrors: [],

			Mirrors: [
				{ Path: BridgeFile("InstallProgressTerminalWorkSpace.ts"), Symbol: "ext-host terminal state mirror", Status: "gated by NativeTerminalStockOwnsExtHost (yielded by earlier Sky lane)" },
			],
		},

		{
			Domain: "configuration.caches",

			Authority: "stock-renderer:ConfigurationService read model plus Mountain configuration store for process-side consumers",

			Services: DeriveServiceFacts(Services, ["Configuration"], ServicesPath),

			CocoonOwnership: null,

			Projections: [],

			Channels: [],

			DomMirrors: [],

			Mirrors: [
				{ Path: "Element/Mountain/Configuration", Symbol: "Mountain configuration cache/store", Status: "report-only: no Sky gate; ownership split is by consumer (renderer read model vs process host)" },
			],
		},

		{
			Domain: "extension.registries",

			Authority: "cocoon:Context.ExtensionRegistry for extension contributions; stock renderer ExtensionService/ExtensionGalleryService read model; Mountain registry for native command dispatch",

			Services: DeriveServiceFacts(Services, ["Extension"], ServicesPath),

			CocoonOwnership: null,

			Projections: [],

			Channels: [],

			DomMirrors: [],

			Mirrors: [
				{ Path: "Element/Cocoon", Symbol: "Context.ExtensionRegistry", Status: "report-only: authoritative for ext-host contributions; Mountain and renderer registries are read models" },

				{ Path: "Element/Mountain", Symbol: "extension registry/cache", Status: "report-only: native command dispatch projection" },
			],
		},
	];

	const ReferencedSources = Array.from(
		new Set([
			ServicesPath,

			CocoonPolicyPath,

			SkyBridgePath,

			SkyEventPath,

			BridgeFile("InstallStatusbar.ts"),

			BridgeFile("InstallDiagnostics.ts"),

			BridgeFile("InstallSCM.ts"),

			BridgeFile("InstallTasksAndDecorations.ts"),

			BridgeFile("InstallProgressTerminalWorkSpace.ts"),

			BridgeFile("InstallLanguageFeatures.ts"),

			BridgeFile("InstallInlineCompletions.ts"),

			BridgeFile("InstallDeadChannelListeners.ts"),
		]),
	).sort();

	const SourceDigests = Object.fromEntries(
		ReferencedSources.map((RelativePath) => [
			RelativePath,

			Sha256(ReadSource(Root, RelativePath)),
		]),
	);

	const AllMirrors = Domains.flatMap((Entry) => Entry.Mirrors);

	const Summary = {
		Domains: Domains.length,

		Deleted: AllMirrors.filter((Mirror) => Mirror.Status.startsWith("deleted")).length,

		Gated: AllMirrors.filter((Mirror) => Mirror.Status.startsWith("gated") || Mirror.Status.startsWith("disabled") || Mirror.Status.startsWith("unreachable")).length,

		Pending: AllMirrors.filter((Mirror) => Mirror.Status.startsWith("pending")).length,

		ReportOnly: AllMirrors.filter((Mirror) => Mirror.Status.startsWith("report-only")).length,

		UpstreamLanguageMethods: CocoonFacts.Language.length,

		UpstreamDiagnosticsMethods: CocoonFacts.Diagnostics.length,

		UpstreamDecorationMethods: CocoonFacts.Decorations.length,
	};

	return {
		Schema: "Land.StateAuthority/1",

		GeneratedBy: ".config/land/state-authority/Generate.mjs",

		DerivedFrom: {
			UpstreamServices: ServicesPath,

			CocoonOwnershipPolicy: CocoonPolicyPath,

			SkyBridgeDirectory: BridgeDirectory,
		},

		Summary,

		SourceDigests,

		Domains,
	};
};
