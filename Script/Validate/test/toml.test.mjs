/**
 * # Script/Validate/test/toml.test: parser unit and property tests
 *
 * Run (read-only, no build): `node --test Script/Validate/test`
 */
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import test from "node:test";
import { GetPath, ParseToml, TomlError } from "../lib/Toml.mjs";
import {
	Mulberry32,
	Pick,
	RandomInt,
	RandomTrickyString,
	RandomWord,
} from "../lib/Property.mjs";
import { RepoRoot } from "../lib/Repository.mjs";

const Read = (Relative) => readFileSync(join(RepoRoot, Relative), "utf8");

test("parses tables, dotted keys, inline tables and arrays", () => {
	const Parsed = ParseToml(
		[
			"# comment",
			"version = 1",
			"",
			"[pair.alpha]",
			'cargo_profile = "dev"',
			"",
			"[alias]",
			'land-alpha = "--config x build -p Mountain --features A,B"',
			"",
			"[dependencies]",
			'Alpha = { workspace = true, features = ["A", "B"], default-features = false }',
			"target.'cfg(windows)'.dependencies = { Beta = { path = \"../Beta\" } }",
			"",
			"[[permission]]",
			'identifier = "allow-x"',
			"commands.allow = [",
			'\t"One", # trailing comment',
			'\t"Two",',
			"]",
			"",
			"[[permission]]",
			'identifier = "allow-y"',
			'commands.allow = ["Three"]',
		].join("\n"),
	);

	assert.equal(Parsed.version, 1);
	assert.equal(GetPath(Parsed, "pair", "alpha", "cargo_profile"), "dev");
	assert.equal(
		GetPath(Parsed, "alias", "land-alpha"),
		"--config x build -p Mountain --features A,B",
	);
	assert.deepEqual(GetPath(Parsed, "dependencies", "Alpha"), {
		"default-features": false,
		features: ["A", "B"],
		workspace: true,
	});
	assert.deepEqual(
		GetPath(Parsed, "dependencies", "target", "cfg(windows)", "dependencies", "Beta"),
		{ path: "../Beta" },
	);
	assert.equal(Parsed.permission.length, 2);
	assert.deepEqual(Parsed.permission[0].commands.allow, ["One", "Two"]);
	assert.deepEqual(Parsed.permission[1].commands.allow, ["Three"]);
});

test("handles basic, literal and multi-line strings with special characters", () => {
	const Parsed = ParseToml(
		[
			'Basic = "hash # bracket ] quote \\" slash \\\\ tab \\t newline \\n unicode \\u00e9"',
			"Literal = 'raw # [ ] \\ backslash'",
			'Multi = """',
			"line one",
			"line two",
			'"""',
			"MultiLiteral = '''",
			"raw one",
			"raw two",
			"'''",
		].join("\n"),
	);

	assert.equal(
		Parsed.Basic,
		'hash # bracket ] quote " slash \\ tab \t newline \n unicode é',
	);
	assert.equal(Parsed.Literal, "raw # [ ] \\ backslash");
	assert.equal(Parsed.Multi, "line one\nline two\n");
	assert.equal(Parsed.MultiLiteral, "raw one\nraw two\n");
});

test("duplicate keys throw TomlError with the line number", () => {
	assert.throws(
		() => ParseToml('[alias]\nland-a = "x"\nland-a = "y"\n', "dup.toml"),
		(Error) => {
			assert.ok(Error instanceof TomlError);
			assert.equal(Error.line, 3);
			assert.match(Error.message, /duplicate key 'land-a'/);
			return true;
		},
	);

	assert.throws(
		() => ParseToml('[pair.a]\nx = "1"\n[pair.a]\nx = "2"\n'),
		TomlError,
	);
});

test("malformed documents throw TomlError", () => {
	for (const Source of [
		"[unterminated\n",
		'key = "unterminated\n',
		"key without equals\n",
		"key = [1, 2\n",
		'key = "value" trailing\n',
		"key = { a = 1\n",
	]) {
		assert.throws(() => ParseToml(Source, "bad.toml"), TomlError, Source);
	}
});

function EscapeBasic(Value) {
	return `"${Value
		.replaceAll("\\", "\\\\")
		.replaceAll('"', '\\"')
		.replaceAll("\n", "\\n")
		.replaceAll("\r", "\\r")
		.replaceAll("\t", "\\t")}"`;
}

function SerializeValue(Value) {
	if (typeof Value === "string") return EscapeBasic(Value);

	if (Array.isArray(Value)) {
		return `[${Value.map((Each) => SerializeValue(Each)).join(", ")}]`;
	}

	return String(Value);
}

function RandomValue(Random) {
	const Kind = RandomInt(Random, 0, 4);

	if (Kind === 0) return RandomTrickyString(Random);
	if (Kind === 1) return RandomInt(Random, -1000, 1000);
	if (Kind === 2) return Random() > 0.5;
	if (Kind === 3) {
		return Array.from({ length: RandomInt(Random, 0, 4) }, () =>
			RandomTrickyString(Random),
		);
	}

	return Array.from({ length: RandomInt(Random, 0, 4) }, () =>
		RandomInt(Random, -50, 50),
	);
}

function RandomDocument(Random) {
	const Document = {};
	const TableCount = RandomInt(Random, 1, 4);

	for (let TableIndex = 0; TableIndex < TableCount; TableIndex++) {
		const Table = {};
		const KeyCount = RandomInt(Random, 1, 5);

		for (let KeyIndex = 0; KeyIndex < KeyCount; KeyIndex++) {
			Table[`${RandomWord(Random, 3)}_${KeyIndex}`] = RandomValue(Random);
		}

		Document[`table_${TableIndex}`] = Table;
	}

	return Document;
}

function SerializeDocument(Document) {
	const Lines = [];

	for (const [TableName, Table] of Object.entries(Document)) {
		Lines.push(`[${TableName}]`);

		for (const [Key, Value] of Object.entries(Table)) {
			Lines.push(`${Key} = ${SerializeValue(Value)}`);
		}

		Lines.push("");
	}

	return Lines.join("\n");
}

test("property: seeded random documents round-trip through ParseToml", () => {
	for (const Seed of [0x1, 0xc0ffee, 0x5eed, 0xdeadbeef, 0x12345678]) {
		const Random = Mulberry32(Seed);

		for (let Round = 0; Round < 60; Round++) {
			const Document = RandomDocument(Random);
			const Text = SerializeDocument(Document);

			try {
				assert.deepEqual(ParseToml(Text, `seed ${Seed} round ${Round}`), Document);
			} catch (Cause) {
				// Surface the failing seed and input for reproduction.
				Cause.message = `seed=0x${Seed.toString(16)} round=${Round}\n${Cause.message}\n--- input ---\n${Text}`;
				throw Cause;
			}
		}
	}
});

test("property: comment stripping never changes strings containing # or [", () => {
	const Random = Mulberry32(0xabcdef);

	for (let Round = 0; Round < 200; Round++) {
		const Key = RandomWord(Random, 4);
		const Value = RandomTrickyString(Random);
		const Text = `# leading comment\n[table]\n${Key} = ${EscapeBasic(Value)} # trailing\n`;

		assert.equal(ParseToml(Text)[`table`][Key], Value);
	}
});

test("repository manifests parse with the expected shapes", () => {
	const Profiles = ParseToml(
		Read(".config/land/profiles.toml"),
		"profiles.toml",
	);

	assert.equal(Object.keys(Profiles.pair).length, 48);
	assert.ok(
		Object.values(Profiles.pair).every(
			(Each) => Each.cargo_profile === "dev" || Each.cargo_profile === "release",
		),
	);

	const Pairings = ParseToml(
		Read(".config/land/generated/pairings.toml"),
		"pairings.toml",
	);

	assert.equal(Object.keys(Pairings.pair).length, 96);
	assert.equal(Object.keys(Pairings.pair).filter((Each) => Each.endsWith("-reactor")).length, 48);

	const Aliases = ParseToml(
		Read(".config/land/generated/aliases.toml"),
		"aliases.toml",
	);

	assert.equal(Object.keys(Aliases.alias).length, 192);

	const Permissions = ParseToml(
		Read("Element/Mountain/permissions/default.toml"),
		"permissions/default.toml",
	);

	assert.ok(Array.isArray(Permissions.permission));
	assert.ok(Permissions.permission[0].commands.allow.length > 0);
	assert.ok(Permissions.permission[0].commands.allow.includes("MountainIPCInvoke"));

	const Mountain = ParseToml(
		Read("Element/Mountain/Cargo.toml"),
		"Element/Mountain/Cargo.toml",
	);

	assert.ok(Mountain.features.ReactorBackend.includes("ReactorIPC"));
	assert.ok(Array.isArray(Mountain.dependencies.tauri.features));
	assert.equal(Mountain.dependencies.tauri["default-features"], false);
	assert.ok(Mountain["build-dependencies"].Maintain !== undefined);
});
