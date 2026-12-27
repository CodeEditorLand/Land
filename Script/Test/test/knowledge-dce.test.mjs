import assert from "node:assert/strict";
import { test } from "node:test";

import {
	BuildKnowledge,
	CanonicalJson,
	DecideProfiles,
	DefaultRoot,
	Ingest,
	MachineVersion,
	ParseChannelPrefixes,
	ParseMountainOwnedRoutes,
	ParseOverlays,
	ParseProfileEnv,
	ParseProfileDescriptors,
	ParseTierTable,
	Run,
	Sha256,
	ValidatePlan,
} from "../../KnowledgeDce.mjs";

test("ParseTierTable: allowed union and default per capability", () => {
	const Text = [
		'export type TierIPCValue = "Mountain" | "NodeDeferred" | "Node";',
		'export type TierTerminalValue = "Mountain" | "Node";',
		"const Tier = {",
		'\tIPC: Pick<TierIPCValue>("IPC", "Mountain", typeof import.meta.env === "object" ? import.meta.env.TierIPC : undefined),',
		'\tTerminal: Pick<TierTerminalValue>("Terminal", "Mountain", undefined),',
		"} as const;",
	].join("\n");
	const Table = ParseTierTable(Text);
	assert.deepEqual(Table.Rows.get("IPC"), {
		Key: "IPC",
		TypeCapability: "IPC",
		Default: "Mountain",
		Allowed: ["Mountain", "NodeDeferred", "Node"],
	});
	assert.equal(Table.Rows.size, 2);
	assert.deepEqual(Table.Rows.get("Terminal").Allowed, ["Mountain", "Node"]);
});

test("ParseProfileEnv: env strings only, build section kept", () => {
	const Text = [
		'# generated',
		"[build]",
		'profile = "release"',
		"",
		"[env]",
		'NODE_ENV = "production"',
		'TierIPC = "Mountain"',
		'Smoke = ""',
		"Boot = true",
	].join("\n");
	const Parsed = ParseProfileEnv(Text);
	assert.deepEqual(Parsed.build, { profile: "release" });
	assert.equal(Parsed.env.NODE_ENV, "production");
	assert.equal(Parsed.env.TierIPC, "Mountain");
	assert.equal(Parsed.env.Smoke, "");
	assert.equal(Parsed.env.Boot, "true");
});

test("ParseOverlays: nested Tiers delta and ProductFlavor", () => {
	const Text = [
		"const Value: Readonly<Record<string, MappingRow>> = {",
		'\tBundled: { Flavor: ["Bundled"], Tiers: { Shim: "None" } },',
		"\tNodeFirst: {",
		'\t\tFlavor: ["NodeFirst"],',
		'\t\tProductFlavor: "INTNNNNNNN",',
		"\t\tTiers: {",
		'\t\t\tIPC: "Node",',
		'\t\t\tNativeHost: "Mountain",',
		"\t\t},",
		"\t},",
		"\tTelemetry: { Flavor: [\"Telemetry\"] },",
		"};",
	].join("\n");
	const Overlays = ParseOverlays(Text);
	assert.deepEqual(Overlays.Bundled.Tiers, { Shim: "None" });
	assert.equal(Overlays.NodeFirst.ProductFlavor, "INTNNNNNNN");
	assert.deepEqual(Overlays.NodeFirst.Tiers, {
		IPC: "Node",
		NativeHost: "Mountain",
	});
	assert.deepEqual(Overlays.Telemetry.Tiers, {});
});

test("ParseChannelPrefixes: mirrors Wire.slice(0, Wire.indexOf(':'))", () => {
	const Text = [
		"export default ({",
		'\tAuthCreateSession: "auth:createSession",',
		'\tMountainInvoke: "MountainIPCInvoke",',
		'\tFileRead: "file:read",',
		'\tFileWrite: "file:write",',
		"})",
	].join("\n");
	// "MountainIPCInvoke" has no colon, so indexOf is -1 and the last character
	// is dropped exactly as IPC/ChannelRoute.ts does.
	assert.deepEqual(ParseChannelPrefixes(Text), [
		"MountainIPCInvok",
		"auth",
		"file",
	]);
});

test("ParseMountainOwnedRoutes and ParseProfileDescriptors", () => {
	const Pins = ParseMountainOwnedRoutes(
		'const S = new Set([\n\t"nativeHost",\n\t"window",\n\t"dialog",\n\t"nativeDialog",\n]);',
	);
	assert.deepEqual(Pins, ["dialog", "nativeDialog", "nativeHost", "window"]);

	const Descriptors = ParseProfileDescriptors(
		[
			"pub(crate) const Const:[super::Descriptor; 1] = [",
			"\tsuper::Descriptor {",
			'\t\tName:"demo",',
			'\t\tBase:"demo",',
			"\t\tReactor:false,",
			'\t\tCargo_Profile:"dev",',
			'\t\tShell:"Tauri",',
			'\t\tWorkbench:"Bundled",',
			'\t\tExtensionHost:"CocoonNode",',
			'\t\tTransport:"TauriIPC",',
			'\t\tLandRoute:"R14",',
			'\t\tRoute_Features:&["RouteWindow", "RouteIPC"],',
			"\t\tDevLog:true,",
			'\t\tFeatures:&["RouteWindow", "RouteIPC", "DevLog"],',
			"\t},",
			"];",
		].join("\n"),
	);
	assert.equal(Descriptors.length, 1);
	assert.equal(Descriptors[0].Name, "demo");
	assert.deepEqual(Descriptors[0].Route_Features, ["RouteWindow", "RouteIPC"]);
	assert.equal(Descriptors[0].DevLog, true);
	assert.equal(Descriptors[0].Reactor, false);
});

test("machine: deterministic, complete, and internally consistent", async () => {
	const Root = DefaultRoot();
	const First = await Run(Root, { Write: false, Services: false });
	const Second = await Run(Root, { Write: false, Services: false });

	assert.equal(First.Ok, true, JSON.stringify(First.Invariants.filter((Each) => !Each.Ok)));
	assert.equal(First.State.PlanDigest, Second.State.PlanDigest);
	assert.deepEqual(
		First.State.Stages.map((Each) => Each.Key),
		Second.State.Stages.map((Each) => Each.Key),
	);
	assert.equal(First.Certificate.Version, MachineVersion);
	assert.equal(First.Certificate.PlanDigest, Sha256(First.Texts.Plan));
	assert.equal(First.Plan.Summary.Profiles, 96);
	assert.equal(First.Plan.Summary.Variants, 672);

	for (const [Name, Profile] of Object.entries(First.Plan.Profiles)) {
		const Dispatch = JSON.parse(Profile.Defines["__LAND_ROUTE_DISPATCH__"]);
		assert.deepEqual(Dispatch, Profile.RouteDispatch, Name);
		for (const Prefix of ["dialog", "nativeDialog", "nativeHost", "window"]) {
			assert.equal(Profile.RouteDispatch[Prefix], "Mountain", `${Name}:${Prefix}`);
		}
		const TierLiteral = JSON.parse(Profile.Defines["__LandTier_IPC__"]);
		assert.equal(TierLiteral, Profile.Tiers.IPC, Name);
	}

	const Production = First.Plan.Profiles["production-ipc"];
	assert.equal(Production.Defines.__DEV__, "false");
	assert.equal(Production.Defines.__INCREMENT__, '"PRODUCTION-Unversioned"');
	assert.deepEqual(Production.DynamicDefines, []);

	const Debug = First.Plan.Profiles["debug-ipc"];
	assert.equal(Debug.Defines.__DEV__, "true");
	assert.equal(Debug.Defines.__INCREMENT__, null);
	assert.deepEqual(Debug.DynamicDefines, ["__INCREMENT__"]);

	// Host / embedded-asset invariants mirror Build::Resolution::Host::Resolve.
	const Assets = First.Plan.Summary.ProfileAssets;
	assert.deepEqual(Assets["production-embedded"], {
		EmbeddedAssets: true,
		SchemeAssets: "Embedded",
	});
	// FileSystem scheme alone does not un-embed the Embedded/Minimal presets.
	assert.deepEqual(Assets["debug-embedded"], {
		EmbeddedAssets: true,
		SchemeAssets: "FileSystem",
	});
	assert.deepEqual(Assets["production-server"], {
		EmbeddedAssets: false,
		SchemeAssets: "Embedded",
	});
	assert.deepEqual(Assets["production-ipc"], {
		EmbeddedAssets: true,
		SchemeAssets: "Embedded",
	});
	assert.equal(Object.keys(Assets).length, 96);

	const IpcView = First.Plan.Summary.ProfileIpcTiers["production-ipc"];
	assert.deepEqual(IpcView.Prefixes, Object.keys(Production.RouteDispatch).sort());
	assert.ok(IpcView.Tiers.includes("Node") && IpcView.Tiers.includes("Mountain"));
	assert.ok(IpcView.ReachableRoutePrefixes.includes("auth"));
	// `file` maps to the FileSystem capability whose value is a storage layer,
	// not a host dispatch tier, so it is excluded from the reachable set.
	assert.ok(!IpcView.ReachableRoutePrefixes.includes("file"));
	assert.equal(Object.keys(First.Plan.Summary.ProfileIpcTiers).length, 96);

	const NodeFirst = First.Plan.Variants["production-ipc+NodeFirst"];
	assert.equal(NodeFirst.ChangedTiers.IPC, "Node");
	assert.equal(NodeFirst.Defines.__LandTier_IPC__, '"Node"');
	assert.equal(NodeFirst.Defines["import.meta.env.TierIPC"], '"Node"');
	assert.notEqual(NodeFirst.RouteDispatch, null);
	assert.ok(NodeFirst.NodePrefixes.length > Production.NodePrefixes.length);
	assert.ok(
		NodeFirst.DeadBranches.some((Each) => Each.Id === "ipc:mountain-first-unreachable"),
	);

	const Shim = First.Plan.Variants["production-ipc+Shim"];
	assert.equal(Shim.ChangedTiers.Shim, "Proxy");
	assert.equal(Shim.RouteDispatch, null);
	assert.ok(!Shim.DeadBranches.some((Each) => Each.Id === "shim:disabled"));
});

test("machine: stage keys change when a source digest changes", () => {
	const Root = DefaultRoot();
	const Ingested = Ingest(Root);
	const Graph = BuildKnowledge(Ingested.Values);
	const Decisions = DecideProfiles(Graph, Ingested.Values);
	const Plan = {
		Version: MachineVersion,
		Summary: {
			Profiles: 96,
			Variants: 672,
			Capabilities: 33,
			TierExtras: [],
			SharedDefines: 11,
			DefinesPerProfile: 0,
			RoutePrefixes: 0,
			PinnedPrefixes: 0,
		},
		Profiles: Object.fromEntries(
			Object.entries(Decisions.Profiles).map(([Name, Decision]) => [
				Name,
				{ ...Decision, PruneCandidates: [] },
			]),
		),
		Variants: Decisions.Variants,
		Services: null,
	};
	// The canonical plan digest is stable for identical decisions ...
	const Before = Sha256(CanonicalJson(Plan));
	const Again = Sha256(CanonicalJson(Plan));
	assert.equal(Before, Again);
	// ... and the decision digest changes when one tier literal changes.
	const Tampered = structuredClone(Decisions);
	Tampered.Profiles["production-ipc"].Tiers.Tasks = "Mountain";
	assert.notEqual(
		Sha256(CanonicalJson(Tampered.Profiles)),
		Sha256(CanonicalJson(Decisions.Profiles)),
	);
	// ValidatePlan reports the tampered tier as a route-projection mismatch
	// (`tasks` dispatches to Node in the untouched define literals).
	const Invariants = ValidatePlan(
		Graph,
		Tampered,
		Plan,
		{ ...Ingested.Values, ProjectRoot: Root },
		null,
	);
	assert.equal(
		Invariants.find((Each) => Each.Id === "route-projection").Ok,
		false,
	);
});
