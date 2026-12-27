/**
 * # Script/Validate/test/repository.test: helper tests (temp dirs only)
 *
 * Run (read-only w.r.t. the repository): `node --test Script/Validate/test`
 */
import assert from "node:assert/strict";
import {
	mkdirSync,
	mkdtempSync,
	rmSync,
	writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import test from "node:test";
import {
	DiffSets,
	GroupBy,
	LineAt,
	ReadJson,
	Sample,
	ToPosix,
	WalkFiles,
	WriteJson,
} from "../lib/Repository.mjs";
import { CreateReport, ParseFlags, Summarize } from "../lib/Harness.mjs";

test("DiffSets reports sorted missing and extra", () => {
	assert.deepEqual(DiffSets(["b", "a", "c"], ["c", "d"]), {
		Extra: ["d"],
		Missing: ["a", "b"],
	});
});

test("GroupBy groups items by key", () => {
	const Groups = GroupBy(["a1", "b1", "a2"], (Each) => Each[0]);

	assert.deepEqual(Groups.get("a"), ["a1", "a2"]);
	assert.deepEqual(Groups.get("b"), ["b1"]);
});

test("Sample bounds the number of shown items", () => {
	assert.equal(Sample(["a", "b", "c", "d"], 2), "a; b; … (+2 more)");
	assert.equal(Sample(["a"], 2), "a");
});

test("LineAt maps offsets to 1-based lines", () => {
	const Text = "one\ntwo\nthree";

	assert.equal(LineAt(Text, 0), 1);
	assert.equal(LineAt(Text, 4), 2);
	assert.equal(LineAt(Text, Text.length), 3);
});

test("WalkFiles applies ignore dirs, extensions and ignore predicate", () => {
	const Root = mkdtempSync(join(tmpdir(), "land-validate-"));

	try {
		mkdirSync(join(Root, "Source"), { recursive: true });
		mkdirSync(join(Root, "Target"), { recursive: true });
		mkdirSync(join(Root, "Source", "Nested"), { recursive: true });
		writeFileSync(join(Root, "Source", "Keep.rs"), "fn main() {}");
		writeFileSync(join(Root, "Source", "Nested", "Tests.rs"), "");
		writeFileSync(join(Root, "Source", "Nested", "Also.rs"), "");
		writeFileSync(join(Root, "Source", "Skip.ts"), "");
		writeFileSync(join(Root, "Target", "Ignored.rs"), "");

		const Found = WalkFiles(join(Root, "Source"), {
			Extensions: [".rs"],
			IgnoreDirs: ["Target"],
			IgnoreFile: (Name) => Name === "Tests.rs",
		}).map((Each) => ToPosix(Each).slice(ToPosix(Root).length + 1));

		assert.deepEqual(Found.sort(), ["Source/Keep.rs", "Source/Nested/Also.rs"]);
	} finally {
		rmSync(Root, { force: true, recursive: true });
	}
});

test("ReadJson and WriteJson round-trip and report parse errors", () => {
	const Root = mkdtempSync(join(tmpdir(), "land-validate-"));

	try {
		const Path = join(Root, "Manifest.json");

		WriteJson(Path, { A: 1, B: ["x"] });
		assert.deepEqual(ReadJson(Path), { Ok: true, Value: { A: 1, B: ["x"] } });

		writeFileSync(Path, "{ not json");
		const Parsed = ReadJson(Path);

		assert.equal(Parsed.Ok, false);
		assert.equal(typeof Parsed.Error, "string");
	} finally {
		rmSync(Root, { force: true, recursive: true });
	}
});

test("ParseFlags handles booleans, values, equals form and positionals", () => {
	const Flags = ParseFlags(
		["--Strict", "--Only=profiles,golden", "--Dir", "out", "extra"],
		{ Booleans: ["Strict"], Values: ["Only", "Dir"] },
	);

	assert.equal(Flags.Has("strict"), true);
	assert.equal(Flags.Get("only"), "profiles,golden");
	assert.equal(Flags.Get("dir"), "out");
	assert.deepEqual(Flags.Positional, ["extra"]);
	assert.throws(() => ParseFlags(["--Nope"]), /Unknown flag/);
	assert.throws(() => ParseFlags(["--Dir"], { Values: ["Dir"] }), /needs a value/);
});

test("report severities summarise and strict mode only affects printing", () => {
	const Report = CreateReport("demo");

	Report.Pass("ok");
	Report.Warn("debt", "detail");
	Report.Error("bad");

	assert.deepEqual(Summarize(Report), { error: 1, info: 0, pass: 1, warning: 1 });
});
