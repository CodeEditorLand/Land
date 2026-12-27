#!/usr/bin/env node
/**
 * Self-tests for Script/Test/ElectronOracle.mjs.
 *
 * Uses only Node built-ins and temp fixtures; never installs Electron, launches
 * it, or touches the real upstream checkout / Land product tree. Run with:
 *
 *   LAND_ELECTRON_ORACLE=1 node Script/Test/ElectronOracle/selftest.mjs
 */

import assert from "node:assert/strict";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { spawnSync } from "node:child_process";
import { fileURLToPath } from "node:url";

import {
	GATE_VARIABLE,
	ORACLE_PINS,
	ORACLE_DEPENDENCIES,
	REPORT_SCHEMA,
	DIFF_SCHEMA,
	DIFF_CATEGORIES,
	RUNNER_FILES,
	isOracleEnabled,
	parseManifest,
	normalizeModuleId,
	buildRunList,
	normalizeOracleReport,
	normalizeLandReports,
	diffReports,
	normalizeError,
	moduleFromFile,
	validateUpstreamPins,
	oracleInstallManifest,
	stageOracleRoot,
	oraclePaths,
	extractMochaJson,
} from "../ElectronOracle.mjs";

const HERE = path.dirname(fileURLToPath(import.meta.url));
const CLI = path.resolve(HERE, "..", "ElectronOracle.mjs");

if (!isOracleEnabled(process.env)) {
	console.error(
		`Refusing to run oracle self-tests: ${GATE_VARIABLE} is not truthy. Set ${GATE_VARIABLE}=1.`,
	);
	process.exit(2);
}

const tests = [];
function test(name, fn) {
	tests.push({ fn, name });
}

function tempDir() {
	return fs.mkdtempSync(
		path.join(os.tmpdir(), "land-electron-oracle-selftest-"),
	);
}

function write(file, content) {
	fs.mkdirSync(path.dirname(file), { recursive: true });
	fs.writeFileSync(file, content);
}

function makeManifest(modules) {
	return JSON.stringify({
		generator: "Rest Test::Stage",
		harness: ["harness.html", "runner.js", "bridge.js", "assert.js"],
		modules: modules.map((module) => ({
			kind: "test",
			layer: "common",
			module,
		})),
		roots: ["vs/base/test/common"],
		schema: 1,
	});
}

test("gate accepts only truthy LAND_ELECTRON_ORACLE values", () => {
	for (const value of ["1", "on", "true", "yes", " YES ", "True"]) {
		assert.equal(isOracleEnabled({ [GATE_VARIABLE]: value }), true, value);
	}
	for (const value of [
		undefined,
		"",
		"0",
		"off",
		"false",
		"no",
		"enabled",
		"2",
	]) {
		assert.equal(
			isOracleEnabled({ [GATE_VARIABLE]: value }),
			false,
			String(value),
		);
	}
});

test("every CLI subcommand refuses without the gate", () => {
	const tmp = tempDir();
	try {
		const env = { ...process.env };
		delete env[GATE_VARIABLE];
		for (const args of [
			["check", "--land-out", tmp],
			["install", "--dry-run"],
			["stage", "--land-out", tmp],
			["run"],
			[
				"diff",
				"--oracle",
				path.join(tmp, "o.json"),
				"--land",
				path.join(tmp, "l.json"),
			],
			["--help"],
		]) {
			const result = spawnSync(process.execPath, [CLI, ...args], {
				encoding: "utf8",
				env,
			});
			assert.equal(result.status, 2, args.join(" "));
			assert.match(result.stderr, /Refusing to run the Electron oracle/);
			assert.match(result.stderr, new RegExp(GATE_VARIABLE));
		}
	} finally {
		fs.rmSync(tmp, { force: true, recursive: true });
	}
});

test("truthy gate reaches check and reports missing prerequisites clearly", () => {
	const tmp = tempDir();
	try {
		const result = spawnSync(
			process.execPath,
			[
				CLI,
				"check",
				"--land-out",
				path.join(tmp, "missing-out"),
				"--json",
			],
			{
				encoding: "utf8",
				env: { ...process.env, [GATE_VARIABLE]: "1" },
			},
		);
		assert.equal(result.status, 1, result.stderr);
		const parsed = JSON.parse(result.stdout);
		assert.equal(parsed.ok, false);
		assert.ok(
			parsed.issues.some(
				(issue) =>
					issue.code === "land-out" &&
					/Land out not found/.test(issue.message),
			),
		);
		assert.ok(
			parsed.issues.some((issue) => issue.code === "oracle-install"),
		);
		assert.ok(
			parsed.issues.some((issue) => issue.code === "oracle-not-staged"),
		);
	} finally {
		fs.rmSync(tmp, { force: true, recursive: true });
	}
});

test("manifest -> runlist is deterministic and rejects unsafe ids", () => {
	const manifest = parseManifest(
		makeManifest([
			"vs/base/test/common/strings.test",
			"vs/base/test/common/arrays.test",
			"vs/base/test/common/strings.test",
		]),
		"fixture",
	);
	const built = buildRunList(manifest);
	assert.deepEqual(built.lines, [
		"vs/base/test/common/strings.test.js",
		"vs/base/test/common/arrays.test.js",
	]);
	assert.equal(
		built.text,
		"vs/base/test/common/strings.test.js\nvs/base/test/common/arrays.test.js\n",
	);
	assert.deepEqual(built.modules, [
		"vs/base/test/common/strings.test",
		"vs/base/test/common/arrays.test",
	]);
	assert.equal(
		normalizeModuleId("src\\vs\\base\\test\\common\\strings.test.ts"),
		"vs/base/test/common/strings.test",
	);
	assert.equal(
		normalizeModuleId("vs/base/test/common/strings.test.js"),
		"vs/base/test/common/strings.test",
	);
	assert.throws(
		() => parseManifest(makeManifest(["../outside.test"]), "fixture"),
		/invalid test module id/,
	);
	assert.throws(
		() =>
			parseManifest(
				makeManifest(["vs/base/common/strings.test"]),
				"fixture",
			),
		/test or tests segment/,
	);
	assert.throws(
		() =>
			parseManifest(
				JSON.stringify({ modules: [], schema: 1 }),
				"fixture",
			),
		/lists no modules/,
	);
	assert.throws(() => parseManifest("{not json", "fixture"), /invalid JSON/);
});

test("oracle normalization derives modules, states and signatures", () => {
	const outDir = path.join(tempDir(), "out");
	const file = (module) => path.join(outDir, ...`${module}.js`.split("/"));
	const raw = {
		failures: [
			{
				duration: 4,
				err: {
					code: "ERR_ASSERTION",
					message:
						"expected 1 to equal 2\n    at Object.<anonymous> (x.js:1:1)",
					name: "AssertionError",
					stack: "AssertionError: expected 1 to equal 2\n    at x",
				},
				file: file("vs/base/test/common/strings.test"),
				fullTitle: "suite fails",
				title: "fails",
			},
		],
		passes: [
			{
				duration: 3,
				file: file("vs/base/test/common/strings.test"),
				fullTitle: "suite passes",
				title: "passes",
			},
		],
		pending: [
			{
				duration: null,
				file: file("vs/base/test/common/arrays.test"),
				fullTitle: "suite skips",
				title: "skips",
			},
		],
		stats: { failures: 1, passes: 1, pending: 1, suites: 2, tests: 3 },
	};
	const normalized = normalizeOracleReport(raw, {
		landOut: outDir,
		manifestModules: [
			"vs/base/test/common/strings.test",
			"vs/base/test/common/arrays.test",
			"vs/base/test/common/missing.test",
		],
	});
	assert.equal(normalized.schema, REPORT_SCHEMA);
	assert.equal(normalized.arm, "electron-oracle");
	const strings = normalized.modules["vs/base/test/common/strings.test"];
	assert.equal(strings.state, "failed");
	assert.equal(strings.passed, 1);
	assert.equal(strings.failed, 1);
	const failed = strings.cases.find((entry) => entry.state === "failed");
	assert.equal(failed.key, "vs/base/test/common/strings.test::suite fails");
	assert.equal(
		failed.error.signature,
		"AssertionError: expected 1 to equal 2",
	);
	assert.equal(
		normalized.modules["vs/base/test/common/arrays.test"].state,
		"pending",
	);
	assert.equal(
		normalized.modules["vs/base/test/common/missing.test"].state,
		"missing",
	);
	assert.equal(
		moduleFromFile("out/vs/base/test/common/strings.test.js"),
		"vs/base/test/common/strings.test",
	);
	assert.equal(
		normalizeError("TypeError: boom\n    at x").signature,
		"TypeError: boom",
	);
	assert.equal(
		normalizeError({ message: "x\r\n  y", name: "AssertionError" })
			.signature,
		"AssertionError: x",
	);
});

test("Land normalization handles failures, module errors and shared-report aliases", () => {
	const land = normalizeLandReports([
		{
			error: null,
			failed: 1,
			failures: [
				{
					full_title: "suite fails",
					message: "AssertionError: expected 1 to equal 2\n at x",
					stack: "AssertionError: expected 1 to equal 2\n at x",
					suite: "suite",
					title: "fails",
				},
			],
			host: "workbench-iframe",
			layer: "common",
			module: "vs/base/test/common/strings.test",
			passed: 1,
			pending: 0,
			schema: 1,
			state: "failed",
		},
		{
			error: "Error: Cannot find module\n at x",
			failed: 0,
			failures: [],
			module: "vs/base/test/common/arrays.test",
			passed: 0,
			pending: 0,
			state: "errored",
		},
	]);
	assert.equal(land.schema, REPORT_SCHEMA);
	assert.equal(land.arm, "land");
	assert.equal(
		land.modules["vs/base/test/common/strings.test"].state,
		"failed",
	);
	assert.equal(
		land.modules["vs/base/test/common/strings.test"].cases[0].error
			.signature,
		"AssertionError: expected 1 to equal 2",
	);
	const errored = land.modules["vs/base/test/common/arrays.test"];
	assert.equal(errored.state, "errored");
	assert.equal(errored.failed, 1);
	assert.equal(errored.cases[0].state, "errored");
	assert.equal(errored.cases[0].error.signature, "Error: Cannot find module");
});

test("diff classifies every category", () => {
	const outDir = path.join(tempDir(), "out");
	const file = (name) =>
		path.join(outDir, "vs", "base", "test", "common", `${name}.test.js`);
	const mod = (name) => `vs/base/test/common/${name}.test`;
	const pass = (name, title) => ({
		duration: 1,
		file: file(name),
		fullTitle: `suite ${name} ${title}`,
		title,
	});
	const fail = (name, title, message) => ({
		duration: 1,
		err: { message, name: "AssertionError" },
		file: file(name),
		fullTitle: `suite ${name} ${title}`,
		title,
	});
	const oracleRaw = {
		failures: [
			fail("b", "fails", "boom"),
			fail("d", "fails", "only oracle"),
			fail("e", "fails", "oracle boom"),
		],
		passes: [
			pass("a", "one"),
			pass("a", "two"),
			pass("c", "ok"),
			pass("g", "ok"),
			pass("i", "one"),
			pass("i", "two"),
		],
		pending: [
			{
				duration: null,
				file: file("h"),
				fullTitle: "suite h skips",
				title: "skips",
			},
		],
		stats: {},
	};
	const oracle = normalizeOracleReport(oracleRaw, {
		landOut: outDir,
		manifestModules: ["a", "b", "c", "d", "e", "f", "g", "h", "i"].map(mod),
	});
	const land = normalizeLandReports([
		{
			failed: 0,
			failures: [],
			module: mod("a"),
			passed: 2,
			pending: 0,
			state: "passed",
		},
		{
			failed: 1,
			failures: [
				{
					full_title: "suite b fails",
					message: "AssertionError: boom",
				},
			],
			module: mod("b"),
			passed: 0,
			pending: 0,
			state: "failed",
		},
		{
			failed: 1,
			failures: [
				{
					full_title: "suite c fails",
					message: "AssertionError: only land",
				},
			],
			module: mod("c"),
			passed: 0,
			pending: 0,
			state: "failed",
		},
		{
			failed: 0,
			failures: [],
			module: mod("d"),
			passed: 1,
			pending: 0,
			state: "passed",
		},
		{
			failed: 1,
			failures: [
				{
					full_title: "suite e fails",
					message: "AssertionError: land boom",
				},
			],
			module: mod("e"),
			passed: 0,
			pending: 0,
			state: "failed",
		},
		{
			failed: 0,
			failures: [],
			module: mod("f"),
			passed: 1,
			pending: 0,
			state: "passed",
		},
		{
			failed: 0,
			failures: [],
			module: mod("h"),
			passed: 1,
			pending: 0,
			state: "passed",
		},
		{
			failed: 0,
			failures: [],
			module: mod("i"),
			passed: 1,
			pending: 0,
			state: "passed",
		},
	]);
	const diff = diffReports(oracle, land, {
		manifestModules: ["a", "b", "c", "d", "e", "f", "g", "h", "i"].map(mod),
	});
	assert.equal(diff.schema, DIFF_SCHEMA);
	const byName = Object.fromEntries(
		diff.modules.map((entry) => [
			entry.module.split("/").pop().replace(".test", ""),
			entry.category,
		]),
	);
	assert.deepEqual(byName, {
		a: "agree-pass",
		b: "shared-candidate",
		c: "land-divergence",
		d: "oracle-only",
		e: "divergent-failure",
		f: "oracle-not-run",
		g: "land-not-run",
		h: "filter-or-support",
		i: "coverage-mismatch",
	});
	assert.deepEqual(
		diff.categories,
		Object.fromEntries(DIFF_CATEGORIES.map((category) => [category, 1])),
	);
	const caseCategories = Object.fromEntries(
		diff.cases.map((entry) => [
			entry.module.split("/").pop().replace(".test", ""),
			entry.category,
		]),
	);
	assert.equal(caseCategories.b, "shared-candidate");
	assert.equal(caseCategories.c, "land-divergence");
	assert.equal(caseCategories.d, "oracle-only");
	assert.equal(caseCategories.e, "divergent-failure");
});

test("pins and install manifest stay fixed to the upstream Electron build", () => {
	const pkg = {
		name: "code-oss-dev",
		nativeBuild: {
			buildFromSource: true,
			disturl: ORACLE_PINS.electronDistUrl,
			msBuildId: ORACLE_PINS.electronMsBuildId,
			runtime: "electron",
			target: ORACLE_PINS.electronVersion,
		},
		packageManager: `pnpm@${ORACLE_PINS.pnpm}`,
		version: ORACLE_PINS.upstreamVersion,
	};
	const remote = {
		nativeBuild: { runtime: "node", target: ORACLE_PINS.nodeVersion },
	};
	assert.equal(
		validateUpstreamPins(pkg, remote, ORACLE_PINS.nodeVersion).ok,
		true,
	);
	const drifted = {
		...pkg,
		nativeBuild: { ...pkg.nativeBuild, target: "45.8.3" },
	};
	const result = validateUpstreamPins(
		drifted,
		remote,
		ORACLE_PINS.nodeVersion,
	);
	assert.equal(result.ok, false);
	assert.ok(
		result.errors.some((message) => /nativeBuild\.target/.test(message)),
	);
	const install = oracleInstallManifest();
	assert.equal(install.dependencies.electron, ORACLE_PINS.electronVersion);
	for (const [name, version] of Object.entries(ORACLE_DEPENDENCIES)) {
		assert.equal(install.dependencies[name], version);
	}
	assert.deepEqual(install.pnpm.onlyBuiltDependencies, ["electron"]);
});

test("Mocha JSON extraction tolerates leading Electron noise", () => {
	const report = {
		failures: [],
		passes: [{ file: "vs/base/test/common/x.test.js", fullTitle: "x" }],
		pending: [],
		stats: { tests: 1 },
	};
	const stdout = `some Electron log\n${JSON.stringify(report, null, 2)}\n`;
	assert.deepEqual(extractMochaJson(stdout), report);
	assert.equal(extractMochaJson("no report here"), null);
});

test("CLI diff loads raw Mocha JSON and Land NDJSON fixtures", () => {
	const tmp = tempDir();
	try {
		const outDir = path.join(tmp, "out");
		const file = (name) =>
			path.join(
				outDir,
				"vs",
				"base",
				"test",
				"common",
				`${name}.test.js`,
			);
		const oracleFile = path.join(tmp, "oracle.json");
		const landFile = path.join(tmp, "land.ndjson");
		const diffFile = path.join(tmp, "diff.json");
		write(
			oracleFile,
			JSON.stringify({
				failures: [
					{
						duration: 1,
						err: { message: "boom", name: "AssertionError" },
						file: file("b"),
						fullTitle: "suite b fails",
						title: "fails",
					},
				],
				passes: [
					{
						duration: 1,
						file: file("a"),
						fullTitle: "suite a one",
						title: "one",
					},
				],
				pending: [],
				stats: { failures: 1, passes: 1, pending: 0, tests: 2 },
			}),
		);
		write(
			landFile,
			[
				JSON.stringify({
					failed: 0,
					failures: [],
					module: "vs/base/test/common/a.test",
					passed: 1,
					pending: 0,
					state: "passed",
				}),
				JSON.stringify({
					failed: 1,
					failures: [
						{
							full_title: "suite b fails",
							message: "AssertionError: boom",
						},
					],
					module: "vs/base/test/common/b.test",
					passed: 0,
					pending: 0,
					state: "failed",
				}),
				"",
			].join("\n"),
		);
		const result = spawnSync(
			process.execPath,
			[
				CLI,
				"diff",
				"--oracle",
				oracleFile,
				"--land",
				landFile,
				"--land-out",
				outDir,
				"--out",
				diffFile,
				"--json",
			],
			{
				encoding: "utf8",
				env: { ...process.env, [GATE_VARIABLE]: "1" },
			},
		);
		assert.equal(result.status, 0, result.stderr);
		const printed = JSON.parse(result.stdout);
		assert.equal(printed.categories["agree-pass"], 1);
		assert.equal(printed.categories["shared-candidate"], 1);
		assert.equal(
			JSON.parse(fs.readFileSync(diffFile, "utf8")).schema,
			DIFF_SCHEMA,
		);
	} finally {
		fs.rmSync(tmp, { force: true, recursive: true });
	}
});

test("stage copies pinned blobs, links Land out, and never deletes the target on restage", () => {
	const tmp = tempDir();
	const upstream = path.join(tmp, "upstream");
	const repo = path.join(tmp, "repo");
	const landTree = path.join(tmp, "land-tree");
	const landOut = path.join(landTree, "out");
	const moduleId = "vs/base/test/common/strings.test";
	const git = (args) => {
		const result = spawnSync("git", ["-C", upstream, ...args], {
			encoding: "utf8",
		});
		assert.equal(
			result.status,
			0,
			`git ${args.join(" ")}: ${result.stderr}`,
		);
		return result.stdout;
	};
	try {
		fs.mkdirSync(upstream, { recursive: true });
		assert.equal(
			spawnSync("git", ["init", "-q", "-b", "main", upstream], {
				encoding: "utf8",
			}).status,
			0,
		);
		write(
			path.join(upstream, "package.json"),
			`${JSON.stringify(
				{
					name: "code-oss-dev",
					nativeBuild: {
						buildFromSource: true,
						disturl: ORACLE_PINS.electronDistUrl,
						msBuildId: ORACLE_PINS.electronMsBuildId,
						runtime: "electron",
						target: ORACLE_PINS.electronVersion,
					},
					packageManager: `pnpm@${ORACLE_PINS.pnpm}`,
					version: ORACLE_PINS.upstreamVersion,
				},
				null,
				2,
			)}\n`,
		);
		write(
			path.join(upstream, "remote", "package.json"),
			`${JSON.stringify({ nativeBuild: { runtime: "node", target: ORACLE_PINS.nodeVersion } })}\n`,
		);
		write(path.join(upstream, ".nvmrc"), `${ORACLE_PINS.nodeVersion}\n`);
		write(path.join(upstream, "product.json"), '{"nameShort":"Fixture"}\n');
		for (const rel of RUNNER_FILES) {
			write(
				path.join(upstream, ...rel.split("/")),
				`// pinned fixture: ${rel}\n`,
			);
		}
		write(
			path.join(
				upstream,
				"test",
				"unit",
				"electron",
				"fixtures",
				"sample.json",
			),
			'{"fixture":true}\n',
		);
		assert.equal(
			spawnSync("git", ["-C", upstream, "add", "-A"], {
				encoding: "utf8",
			}).status,
			0,
		);
		assert.equal(
			spawnSync(
				"git",
				[
					"-C",
					upstream,
					"-c",
					"user.name=Oracle Test",
					"-c",
					"user.email=oracle@example.invalid",
					"commit",
					"-qm",
					"fixture",
				],
				{ encoding: "utf8" },
			).status,
			0,
		);
		const commit = git(["rev-parse", "HEAD"]).trim();

		write(
			path.join(landOut, "vs", "land-test", "manifest.json"),
			`${makeManifest([moduleId])}\n`,
		);
		write(
			path.join(landOut, ...`${moduleId}.js`.split("/")),
			"export {};\n",
		);
		write(
			path.join(
				landOut,
				"vs",
				"platform",
				"protocol",
				"electron-main",
				"remoteResourceProtocol.js",
			),
			"export {};\n",
		);
		write(
			path.join(
				landOut,
				"vs",
				"server",
				"node",
				"remoteResourceResponse.js",
			),
			"export {};\n",
		);
		for (const name of [
			"product.json",
			"package.json",
			"remote/package.json",
		]) {
			write(
				path.join(landTree, name),
				`${JSON.stringify({ name: `land-${name}` })}\n`,
			);
		}

		const receipt = stageOracleRoot({
			landOut,
			repoRoot: repo,
			upstreamDir: upstream,
		});
		const paths = oraclePaths(repo);
		assert.equal(receipt.upstreamCommit, commit);
		assert.equal(receipt.pins.electronVersion, ORACLE_PINS.electronVersion);
		assert.equal(receipt.metadata["product.json"], "land");
		assert.equal(receipt.modules[0], moduleId);
		assert.equal(
			fs.readFileSync(
				path.join(
					paths.rootDir,
					"test",
					"unit",
					"electron",
					"index.js",
				),
				"utf8",
			),
			"// pinned fixture: test/unit/electron/index.js\n",
		);
		assert.equal(
			fs.readFileSync(
				path.join(
					paths.rootDir,
					"test",
					"unit",
					"electron",
					"fixtures",
					"sample.json",
				),
				"utf8",
			),
			'{"fixture":true}\n',
		);
		assert.equal(
			fs.lstatSync(path.join(paths.rootDir, "out")).isSymbolicLink(),
			true,
		);
		assert.equal(
			fs.readFileSync(
				path.join(
					paths.rootDir,
					"out",
					"vs",
					"land-test",
					"manifest.json",
				),
				"utf8",
			),
			fs.readFileSync(
				path.join(landOut, "vs", "land-test", "manifest.json"),
				"utf8",
			),
		);
		assert.equal(
			fs.readFileSync(paths.runListPath, "utf8"),
			`${moduleId}.js\n`,
		);
		assert.equal(git(["status", "--porcelain"]), "");
		assert.equal(fs.existsSync(path.join(upstream, "node_modules")), false);
		assert.equal(fs.existsSync(path.join(upstream, "out")), false);

		// Restaging must remove only the link, never the Land out target.
		stageOracleRoot({ landOut, repoRoot: repo, upstreamDir: upstream });
		assert.equal(
			fs.existsSync(path.join(landOut, ...`${moduleId}.js`.split("/"))),
			true,
		);
		assert.equal(
			fs.existsSync(
				path.join(landOut, "vs", "land-test", "manifest.json"),
			),
			true,
		);

		// Safe copy mode must produce a real directory, not a link.
		stageOracleRoot({
			copyOut: true,
			landOut,
			repoRoot: repo,
			upstreamDir: upstream,
		});
		assert.equal(
			fs.lstatSync(path.join(paths.rootDir, "out")).isSymbolicLink(),
			false,
		);
		assert.equal(
			fs.existsSync(
				path.join(
					paths.rootDir,
					"out",
					"vs",
					"land-test",
					"manifest.json",
				),
			),
			true,
		);
		assert.equal(git(["status", "--porcelain"]), "");
	} finally {
		fs.rmSync(tmp, { force: true, recursive: true });
	}
});

let failed = 0;
for (const { name, fn } of tests) {
	try {
		fn();
		console.log(`ok - ${name}`);
	} catch (error) {
		failed += 1;
		console.error(`not ok - ${name}`);
		console.error(error?.stack ?? error);
	}
}
console.log(`\n${tests.length - failed}/${tests.length} self-tests passed`);
process.exitCode = failed === 0 ? 0 : 1;
