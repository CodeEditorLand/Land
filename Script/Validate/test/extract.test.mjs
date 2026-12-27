/**
 * # Script/Validate/test/extract.test: extractor unit and property tests
 *
 * Run (read-only, no build): `node --test Script/Validate/test`
 */
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import test from "node:test";
import {
	DeriveIcon,
	ExtractDefineTable,
	ExtractDescriptorEntries,
	ExtractGenerateHandler,
	ExtractIconKeys,
	ExtractImportMetaEnv,
	ExtractPresetRows,
	ExtractProcessEnv,
	ExtractRustDefineTable,
	MaskStrings,
	ParseAlias,
	SplitCsv,
	StripComments,
} from "../lib/Extract.mjs";
import {
	Mulberry32,
	RandomInt,
	RandomWord,
} from "../lib/Property.mjs";
import { RepoRoot } from "../lib/Repository.mjs";

const Read = (Relative) => readFileSync(join(RepoRoot, Relative), "utf8");

test("StripComments blanks comments but keeps strings, length and newlines", () => {
	const Source = [
		'const Url = "http://example.test/#not-a-comment"; // real comment',
		"/* block",
		"   comment */ const Keep = 1;",
		"<!-- html comment -->",
		"const Template = `line // not comment`;",
	].join("\n");
	const Stripped = StripComments(Source);

	assert.equal(Stripped.length, Source.length);
	assert.equal(Stripped.split("\n").length, Source.split("\n").length);
	assert.match(Stripped, /http:\/\/example\.test\/#not-a-comment/);
	assert.match(Stripped, /`line \/\/ not comment`/);
	assert.doesNotMatch(Stripped, /real comment/);
	assert.doesNotMatch(Stripped, /block/);
	assert.doesNotMatch(Stripped, /html comment/);
	assert.match(Stripped, /const Keep = 1;/);
});

test("property: StripComments preserves length and newline count for random snippets", () => {
	const Random = Mulberry32(0x51c0de);

	for (let Round = 0; Round < 300; Round++) {
		const Parts = [];

		for (let Index = 0; Index < RandomInt(Random, 1, 12); Index++) {
			const Kind = RandomInt(Random, 0, 5);

			if (Kind === 0) Parts.push(`// ${RandomWord(Random, 8)}`);
			else if (Kind === 1) Parts.push(`/* ${RandomWord(Random, 5)}\n${RandomWord(Random, 4)} */`);
			else if (Kind === 2) Parts.push(`"${RandomWord(Random, 5)}//${RandomWord(Random, 3)}"`);
			else if (Kind === 3) Parts.push(`'${RandomWord(Random, 5)}/*x*/'`);
			else if (Kind === 4) Parts.push("<!-- c -->");
			else Parts.push(RandomWord(Random, 6));
		}

		const Source = Parts.join("\n");
		const Stripped = StripComments(Source);

		assert.equal(Stripped.length, Source.length);
		assert.equal(Stripped.split("\n").length, Source.split("\n").length);
	}
});

test("MaskStrings blanks string contents but keeps identifiers and quotes", () => {
	const Source = 'globalThis.__LandTiers; const Message = "globalThis.__LandTiers";';
	const Masked = MaskStrings(Source);

	assert.equal(Masked.length, Source.length);
	assert.equal((Masked.match(/__LandTiers/g) ?? []).length, 1);
	assert.ok(Masked.startsWith("globalThis.__LandTiers"));
});

test("ExtractGenerateHandler reads cfg-gated and unconditional commands", () => {
	const Source = [
		"\t\t.invoke_handler(tauri::generate_handler![",
		"\t\t\tcrate::Binary::Host::Tray::SwitchTrayIcon::SwitchTrayIcon,",
		"",
		"\t\t\tcrate::Binary::IPC::Message::InvokeCommand::MountainIPCInvoke,",
		"",
		'\t\t\t#[cfg(feature = "DebugREPL")]',
		"\t\t\tcrate::Binary::Host::DebugREPL::ResultCommand::DebugREPLResult,",
		"",
		'\t\t\t#[cfg(feature = "MistDNS")]',
		"\t\t\tcrate::Binary::Build::Support::DNSCommands::Command::Server::dns_get_server_info,",
		"\t\t])",
	].join("\n");
	const Handler = ExtractGenerateHandler(Source);

	assert.ok(Handler);
	assert.deepEqual(
		Handler.entries.map((Each) => [Each.name, Each.cfg]),
		[
			["SwitchTrayIcon", null],
			["MountainIPCInvoke", null],
			["DebugREPLResult", "feature:DebugREPL"],
			["dns_get_server_info", "feature:MistDNS"],
		],
	);
});

test("ExtractGenerateHandler returns null without a handler block", () => {
	assert.equal(ExtractGenerateHandler("fn Main() {}"), null);
});

test("property: random blank lines and comments do not change the handler list", () => {
	const Random = Mulberry32(0x4a11d);

	for (let Round = 0; Round < 100; Round++) {
		const Names = Array.from(
			{ length: RandomInt(Random, 1, 6) },
			(_, Index) => `Command${Index}`,
		);
		const Lines = ["\t\t.invoke_handler(tauri::generate_handler!["];

		for (const [Index, Name] of Names.entries()) {
			if (Index % 2 === 1) Lines.push('\t\t\t#[cfg(feature = "SomeFeature")]');

			if (Random() > 0.5) Lines.push("");

			if (Random() > 0.7) Lines.push(`\t\t\t// ${RandomWord(Random, 6)}`);

			Lines.push(`\t\t\tcrate::Some::Path::${Name},`);
		}

		Lines.push("\t\t])");

		const Handler = ExtractGenerateHandler(Lines.join("\n"));

		assert.ok(Handler);
		assert.deepEqual(
			Handler.entries.map((Each) => Each.name),
			Names,
		);
	}
});

test("ParseAlias accepts only the generated command shape", () => {
	assert.deepEqual(
		ParseAlias(
			"--config .config/land/generated/profiles/production.toml build -p Mountain --features RouteWindow,RouteIPC",
		),
		{
			config: ".config/land/generated/profiles/production.toml",
			features: ["RouteWindow", "RouteIPC"],
			verb: "build",
		},
	);
	assert.deepEqual(
		ParseAlias(
			"--config .config/land/generated/profiles/production.toml check -p Mountain --features RouteWindow",
		),
		{
			config: ".config/land/generated/profiles/production.toml",
			features: ["RouteWindow"],
			verb: "check",
		},
	);

	for (const Bad of [
		"",
		"--config x build -p Rest --features A",
		"--config x test -p Mountain --features A",
		"build -p Mountain",
		"--config x build -p Mountain --features A B",
	]) {
		assert.equal(ParseAlias(Bad), null, Bad);
	}
});

test("property: random feature lists round-trip through the alias shape", () => {
	const Random = Mulberry32(0xa11a5);

	for (let Round = 0; Round < 100; Round++) {
		const Features = Array.from(
			{ length: RandomInt(Random, 1, 6) },
			(_, Index) => `${RandomWord(Random, 5, "ABCDEFGHIJKLMNOPQRSTUVWXYZ")}${Index}`,
		);
		const Verb = Random() > 0.5 ? "build" : "check";
		const Config = `.config/land/generated/profiles/${RandomWord(Random, 8)}.toml`;
		const Raw = `--config ${Config} ${Verb} -p Mountain --features ${Features.join(",")}`;
		const Parsed = ParseAlias(Raw);

		assert.ok(Parsed, Raw);
		assert.deepEqual(Parsed, { config: Config, features: Features, verb: Verb });
	}
});

test("SplitCsv trims and drops empty items", () => {
	assert.deepEqual(SplitCsv(" A, B ,,C "), ["A", "B", "C"]);
	assert.deepEqual(SplitCsv(undefined), []);
	assert.deepEqual(SplitCsv(""), []);
});

test("generated descriptors parse into 96 entries with expected fields", () => {
	const Entries = ExtractDescriptorEntries(
		Read(".config/land/generated/Profile_Descriptors.rs"),
	);

	assert.equal(Entries.length, 96);
	assert.equal(new Set(Entries.map((Each) => Each.Name)).size, 96);

	const Production = Entries.find((Each) => Each.Name === "production");
	const Reactor = Entries.find((Each) => Each.Name === "production-reactor");

	assert.ok(Production);
	assert.equal(Production.Base, "production");
	assert.equal(Production.Reactor, false);
	assert.equal(Production.Cargo_Profile, "release");
	assert.equal(Production.Preset, "Sidecar");
	assert.equal(Production.Shell, "Tauri");
	assert.equal(Production.Icon, "rustonly");
	assert.deepEqual(Production.Route_Features, ["RouteWindow", "RouteIPC", "RouteCocoon"]);
	assert.deepEqual(Production.Features, ["RouteWindow", "RouteIPC", "RouteCocoon"]);
	assert.equal(Production.DevLog, false);

	assert.ok(Reactor);
	assert.equal(Reactor.Base, "production");
	assert.equal(Reactor.Reactor, true);
	assert.equal(Reactor.Icon, "reactor");
	assert.deepEqual(Reactor.Features, [
		"ReactorBackend",
		"RouteWindow",
		"RouteIPC",
		"RouteCocoon",
	]);
});

test("route presets parse into 23 rows", () => {
	const Presets = ExtractPresetRows(
		Read("Element/Mountain/Configuration/Source/Route/Table/Presets.rs"),
	);

	assert.equal(Presets.size, 23);
	assert.deepEqual(Presets.get("Sidecar"), {
		extensionHost: "CocoonNode",
		presetCompile: "Static,ExtensionHost",
		shell: "Tauri",
		transport: "TauriIPC",
		workbench: "Static",
	});
	assert.deepEqual(Presets.get("ServerBrowser"), {
		extensionHost: "ServerNode",
		presetCompile: "Server",
		shell: "Browser",
		transport: "ServerWS",
		workbench: "Server",
	});
});

test("icon keys parse and DeriveIcon follows Of_Environment precedence", () => {
	const Keys = ExtractIconKeys(
		Read("Element/Maintain/Configuration/Source/Icon/Variant.rs"),
	);

	assert.deepEqual(
		[...Keys].sort(),
		["bundled", "default", "embedded", "full", "nodefirst", "reactor", "rustonly"],
	);

	const Base = { LandPreset: "Sidecar", Pack: "", Variant: "Mountain" };

	assert.equal(DeriveIcon({ ...Base }, Keys), "rustonly");
	assert.equal(DeriveIcon({ ...Base, IconVariant: "reactor" }, Keys), "reactor");
	assert.equal(DeriveIcon({ ...Base, CargoFeatures: "ReactorBackend,RouteWindow" }, Keys), "reactor");
	assert.equal(DeriveIcon({ ...Base, CargoFeatures: "RestReactorBuild" }, Keys), "reactor");
	assert.equal(DeriveIcon({ ...Base, LandPreset: "Minimal" }, Keys), "embedded");
	assert.equal(DeriveIcon({ ...Base, LandPreset: "Embedded" }, Keys), "embedded");
	assert.equal(DeriveIcon({ ...Base, Pack: "workbench" }, Keys), "bundled");
	assert.equal(DeriveIcon({ ...Base, Variant: "Bundled/Sessions" }, Keys), "bundled");
	assert.equal(DeriveIcon({ ...Base, Variant: "Node" }, Keys), "nodefirst");
	assert.equal(DeriveIcon({ ...Base, Variant: "Electron" }, Keys), "full");
	assert.equal(DeriveIcon({ ...Base, Variant: "Other" }, Keys), "default");
});

test("ExtractImportMetaEnv classifies dot, bracket, dynamic and bare reads", () => {
	const Source =
		"import.meta.env.DEV; import.meta.env.TierIPC; import.meta.env['X']; import.meta.env[Key]; import.meta.env;";
	const Accesses = ExtractImportMetaEnv(Source);

	assert.deepEqual(
		Accesses.map((Each) => [Each.kind, Each.key]),
		[
			["dot", "DEV"],
			["dot", "TierIPC"],
			["bracket", "X"],
			["dynamic", null],
			["bare", null],
		],
	);
});

test("ExtractProcessEnv finds process.env reads", () => {
	assert.equal(ExtractProcessEnv("process.env.A; notprocess.env; process.env;").length, 2);
});

test("shared define tables agree between Rust source and generated TS mirror", () => {
	const RustEntries = ExtractRustDefineTable(
		Read("Element/Common/Configuration/Source/Runtime/Build/Define/Table.rs"),
	);
	const TsEntries = ExtractDefineTable(
		Read("Element/Wind/Source/Configuration/Defines.ts"),
	);

	assert.equal(RustEntries.length, 11);
	assert.equal(TsEntries.length, 11);

	const RustMap = new Map(RustEntries.map((Each) => [Each.Define, Each]));

	for (const Entry of TsEntries) {
		assert.deepEqual(
			{
				Default: RustMap.get(Entry.Define)?.Default,
				Env: RustMap.get(Entry.Define)?.Env,
				Kind: RustMap.get(Entry.Define)?.Kind,
			},
			{ Default: Entry.Default, Env: Entry.Env, Kind: Entry.Kind },
			Entry.Define,
		);
	}
});
