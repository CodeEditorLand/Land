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
	tests.push({ name, fn });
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
		schema: 1,
		generator: "Rest Test::Stage",
		roots: ["vs/base/test/common"],
		harness: ["harness.html", "runner.js", "bridge.js", "assert.js"],
		modules: modules.map((module) => ({
			module,
			layer: "common",
			kind: "test",
		})),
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
				env,
				encoding: "utf8",
			});
			assert.equal(result.status, 2, args.join(" "));
			assert.match(result.stderr, /Refusing to run the Electron oracle/);
			assert.match(result.stderr, new RegExp(GATE_VARIABLE));
		}
	} finally {
		fs.rmSync(tmp, { recursive: true, force: true });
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
				env: { ...process.env, [GATE_VARIABLE]: "1" },
				encoding: "utf8",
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
		fs.rmSync(tmp, { recursive: true, force: true });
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
				JSON.stringify({ schema: 1, modules: [] }),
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
		stats: { suites: 2, tests: 3, passes: 1, pending: 1, failures: 1 },
		passes: [
			{
				title: "passes",
				fullTitle: "suite passes",
				file: file("vs/base/test/common/strings.test"),
				duration: 3,
			},
		],
		failures: [
			{
				title: "fails",
				fullTitle: "suite fails",
				file: file("vs/base/test/common/strings.test"),
				duration: 4,
				err: {
					name: "AssertionError",
					code: "ERR_ASSERTION",
					message:
						"expected 1 to equal 2\n    at Object.<anonymous> (x.js:1:1)",
					stack: "AssertionError: expected 1 to equal 2\n    at x",
				},
			},
		],
		pending: [
			{
				title: "skips",
				fullTitle: "suite skips",
				file: file("vs/base/test/common/arrays.test"),
				duration: null,
			},
		],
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
		normalizeError({ name: "AssertionError", message: "x\r\n  y" })
			.signature,
		"AssertionError: x",
	);
});

test("Land normalization handles failures, module errors and shared-report aliases", () => {
	const land = normalizeLandReports([
		{
			schema: 1,
			module: "vs/base/test/common/strings.test",
			layer: "common",
			host: "workbench-iframe",
			state: "failed",
			passed: 1,
			failed: 1,
			pending: 0,
			failures: [
				{
					suite: "suite",
					title: "fails",
					full_title: "suite fails",
					message: "AssertionError: expected 1 to equal 2\n at x",
					stack: "AssertionError: expected 1 to equal 2\n at x",
				},
			],
			error: null,
		},
		{
			module: "vs/base/test/common/arrays.test",
			state: "errored",
			passed: 0,
			failed: 0,
			pending: 0,
			failures: [],
			error: "Error: Cannot find module\n at x",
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
		title,
		fullTitle: `suite ${name} ${title}`,
		file: file(name),
		duration: 1,
	});
	const fail = (name, title, message) => ({
		title,
		fullTitle: `suite ${name} ${title}`,
		file: file(name),
		duration: 1,
		err: { name: "AssertionError", message },
	});
	const oracleRaw = {
		stats: {},
		passes: [
			pass("a", "one"),
			pass("a", "two"),
			pass("c", "ok"),
			pass("g", "ok"),
			pass("i", "one"),
			pass("i", "two"),
		],
		failures: [
			fail("b", "fails", "boom"),
			fail("d", "fails", "only oracle"),
			fail("e", "fails", "oracle boom"),
		],
		pending: [
			{
				title: "skips",
				fullTitle: "suite h skips",
				file: file("h"),
				duration: null,
			},
		],
	};
	const oracle = normalizeOracleReport(oracleRaw, {
		landOut: outDir,
		manifestModules: ["a", "b", "c", "d", "e", "f", "g", "h", "i"].map(mod),
	});
	const land = normalizeLandReports([
		{
			module: mod("a"),
			state: "passed",
			passed: 2,
			failed: 0,
			pending: 0,
			failures: [],
		},
		{
			module: mod("b"),
			state: "failed",
			passed: 0,
			failed: 1,
			pending: 0,
			failures: [
				{
					full_title: "suite b fails",
					message: "AssertionError: boom",
				},
			],
		},
		{
			module: mod("c"),
			state: "failed",
			passed: 0,
			failed: 1,
			pending: 0,
			failures: [
				{
					full_title: "suite c fails",
					message: "AssertionError: only land",
				},
			],
		},
		{
			module: mod("d"),
			state: "passed",
			passed: 1,
			failed: 0,
			pending: 0,
			failures: [],
		},
		{
			module: mod("e"),
			state: "failed",
			passed: 0,
			failed: 1,
			pending: 0,
			failures: [
				{
					full_title: "suite e fails",
					message: "AssertionError: land boom",
				},
			],
		},
		{
			module: mod("f"),
			state: "passed",
			passed: 1,
			failed: 0,
			pending: 0,
			failures: [],
		},
		{
			module: mod("h"),
			state: "passed",
			passed: 1,
			failed: 0,
			pending: 0,
			failures: [],
		},
		{
			module: mod("i"),
			state: "passed",
			passed: 1,
			failed: 0,
			pending: 0,
			failures: [],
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
		version: ORACLE_PINS.upstreamVersion,
		packageManager: `pnpm@${ORACLE_PINS.pnpm}`,
		nativeBuild: {
			runtime: "electron",
			target: ORACLE_PINS.electronVersion,
			disturl: ORACLE_PINS.electronDistUrl,
			msBuildId: ORACLE_PINS.electronMsBuildId,
			buildFromSource: true,
		},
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
		stats: { tests: 1 },
		passes: [{ fullTitle: "x", file: "vs/base/test/common/x.test.js" }],
		failures: [],
		pending: [],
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
				stats: { tests: 2, passes: 1, failures: 1, pending: 0 },
				passes: [
					{
						title: "one",
						fullTitle: "suite a one",
						file: file("a"),
						duration: 1,
					},
				],
				failures: [
					{
						title: "fails",
						fullTitle: "suite b fails",
						file: file("b"),
						duration: 1,
						err: { name: "AssertionError", message: "boom" },
					},
				],
				pending: [],
			}),
		);
		write(
			landFile,
			[
				JSON.stringify({
					module: "vs/base/test/common/a.test",
					state: "passed",
					passed: 1,
					failed: 0,
					pending: 0,
					failures: [],
				}),
				JSON.stringify({
					module: "vs/base/test/common/b.test",
					state: "failed",
					passed: 0,
					failed: 1,
					pending: 0,
					failures: [
						{
							full_title: "suite b fails",
							message: "AssertionError: boom",
						},
					],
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
				env: { ...process.env, [GATE_VARIABLE]: "1" },
				encoding: "utf8",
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
		fs.rmSync(tmp, { recursive: true, force: true });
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
					version: ORACLE_PINS.upstreamVersion,
					packageManager: `pnpm@${ORACLE_PINS.pnpm}`,
					nativeBuild: {
						runtime: "electron",
						target: ORACLE_PINS.electronVersion,
						disturl: ORACLE_PINS.electronDistUrl,
						msBuildId: ORACLE_PINS.electronMsBuildId,
						buildFromSource: true,
					},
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
			repoRoot: repo,
			upstreamDir: upstream,
			landOut,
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
		stageOracleRoot({ repoRoot: repo, upstreamDir: upstream, landOut });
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
			repoRoot: repo,
			upstreamDir: upstream,
			landOut,
			copyOut: true,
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
		fs.rmSync(tmp, { recursive: true, force: true });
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
