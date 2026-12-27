#!/usr/bin/env node
/**
 * # Script/Test/ElectronOracle.mjs: opt-in upstream Electron unit-test oracle
 *
 * Runs the real upstream VS Code Electron unit-test runner against Land's
 * compiled `out` tree, and compares its report with Land's own harness report.
 * This is development tooling, not a product asset: it lives outside Cargo and
 * the pnpm workspace and is never called by a product or normal test build.
 *
 * ## Gate
 *
 * Every CLI subcommand refuses unless `LAND_ELECTRON_ORACLE` is truthy
 * (`1`, `on`, `true` or `yes`, trimmed, ASCII case-insensitive). `install` and
 * `stage` write only under `<repo>/Target/ElectronOracle/`; the upstream
 * submodule is read with `git show`/`git ls-tree` and is never modified.
 *
 * ## Commands
 *
 *   check   --land-out <out> [--json]
 *   install [--dry-run] [--offline]
 *   stage   --land-out <out> [--copy-out]
 *   run     [--manifest <manifest.json> | --runlist <file>] [--grep <text>] [--timeout <ms>]
 *   diff    --oracle <oracle.json> --land <land-report.json|ndjson>
 *           [--manifest <manifest.json>] [--land-out <out>] [--out <diff.json>] [--json]
 *
 * ## Report shapes
 *
 * Normalized oracle/Land report: `land.electron-oracle.report.v1`
 * `{schema, arm, generatedAt, expectedModules, modules:{<id>:{module, layer,
 *   state, passed, failed, pending, cases:[{key, module, fullTitle, title,
 *   state, error:{name, code, message, signature, stack}, duration}]}},
 *   cases:[...]}`.
 *
 * Diff: `land.electron-oracle.diff.v1` with `categories` counts and per-module
 * / per-case categories. A shared failure is only a *candidate*: both arms
 * consume the same Land-compiled JS, so proving an upstream bug needs a
 * pristine-upstream baseline (deferred).
 *
 * ## Limits
 *
 * - Does not download Electron or install dependencies unless `install` is
 *   explicitly invoked (never from `check`, `stage`, `run` or `diff`).
 * - `run` executes the oracle only; it does not launch Land or collect the
 *   Land-arm report. Feed that report to `diff`.
 * - The oracle runs the same Land-compiled tests as Land's harness; it cannot
 *   by itself separate an upstream test bug from a Land rewrite in the product.
 */

import fs from "node:fs";
import path from "node:path";
import crypto from "node:crypto";
import { spawnSync } from "node:child_process";
import { fileURLToPath } from "node:url";

const HERE = path.dirname(fileURLToPath(import.meta.url));
const DEFAULT_REPO_ROOT = path.resolve(HERE, "..", "..");
const UPSTREAM_REL = path.join(
	"Dependency",
	"Microsoft",
	"Dependency",
	"Editor",
);

/** Environment variable that gates every subcommand. */
export const GATE_VARIABLE = "LAND_ELECTRON_ORACLE";

/** Values accepted as truthy, matching Rest's `LandTestMode` gate. */
export const TRUTHY_VALUES = Object.freeze(["1", "on", "true", "yes"]);

/** Pins read from the upstream checkout this oracle was written against. */
export const ORACLE_PINS = Object.freeze({
	electronDistUrl: "https://electronjs.org/headers",
	electronMsBuildId: "16369607",
	electronVersion: "45.8.2",
	nodeVersion: "24.23.0",
	pnpm: "12.26.0",
	upstreamVersion: "1.152.0",
});

/**
 * Oracle-only dependency pins, resolved from the upstream lockfile. Electron is
 * deliberately installed in the disposable oracle directory, never in Land's
 * root node_modules, product tree or pnpm lockfile.
 */
export const ORACLE_DEPENDENCIES = Object.freeze({
	"@vscode/proxy-agent": "0.48.0",
	"glob": "5.0.15",
	"istanbul-lib-coverage": "3.2.2",
	"istanbul-lib-instrument": "6.0.3",
	"istanbul-lib-report": "3.0.1",
	"istanbul-lib-source-maps": "4.0.1",
	"istanbul-reports": "3.1.6",
	"minimatch": "3.1.5",
	"minimist": "1.2.8",
	"mocha": "10.8.2",
	"mocha-junit-reporter": "2.2.1",
	"sinon": "12.0.1",
	"sinon-test": "3.1.3",
});

/** Runner files copied verbatim from pinned upstream git blobs. */
export const RUNNER_FILES = Object.freeze([
	"test/unit/package.json",
	"test/unit/assert.js",
	"test/unit/coverage.js",
	"test/unit/fullJsonStreamReporter.js",
	"test/unit/parallel.ts",
	"test/unit/reporter.js",
	"test/unit/electron/index.js",
	"test/unit/electron/preload.js",
	"test/unit/electron/renderer.html",
	"test/unit/electron/renderer.js",
	"test/unit/electron/testFiles.ts",
]);

const FIXTURE_PREFIX = "test/unit/electron/fixtures";
const REQUIRED_BOOTSTRAP = Object.freeze([
	"vs/platform/protocol/electron-main/remoteResourceProtocol.js",
	"vs/server/node/remoteResourceResponse.js",
]);
const OPTIONAL_BOOTSTRAP = Object.freeze([
	"vs/platform/protocol/electron-main/protocolMainService.js",
	"vs/platform/browserView/electron-main/browserView.js",
]);
const LAND_METADATA = Object.freeze([
	"product.json",
	"package.json",
	"remote/package.json",
]);

export const REPORT_SCHEMA = "land.electron-oracle.report.v1";
export const RECEIPT_SCHEMA = "land.electron-oracle.receipt.v1";
export const DIFF_SCHEMA = "land.electron-oracle.diff.v1";
export const RUN_SCHEMA = "land.electron-oracle.run.v1";

/** Categories emitted by `diffReports`. */
export const DIFF_CATEGORIES = Object.freeze([
	"agree-pass",
	"shared-candidate",
	"land-divergence",
	"oracle-only",
	"divergent-failure",
	"oracle-not-run",
	"land-not-run",
	"filter-or-support",
	"coverage-mismatch",
]);

export class OracleError extends Error {
	constructor(message) {
		super(message);
		this.name = "OracleError";
	}
}

export function isOracleEnabled(env = process.env) {
	return TRUTHY_VALUES.includes(
		String(env[GATE_VARIABLE] ?? "")
			.trim()
			.toLowerCase(),
	);
}

export function oraclePaths(repoRoot = DEFAULT_REPO_ROOT) {
	const oracleRoot = path.join(repoRoot, "Target", "ElectronOracle");
	return {
		cacheDir: path.join(oracleRoot, "cache"),
		installDir: path.join(oracleRoot, "install"),
		normalizedReportPath: path.join(
			oracleRoot,
			"reports",
			"oracle.normalized.json",
		),
		oracleReportPath: path.join(oracleRoot, "reports", "oracle.json"),
		oracleRoot,
		receiptPath: path.join(oracleRoot, "receipt.json"),
		repoRoot,
		reportsDir: path.join(oracleRoot, "reports"),
		rootDir: path.join(oracleRoot, "root"),
		runDir: path.join(oracleRoot, "run"),
		runListPath: path.join(oracleRoot, "run", "runlist.txt"),
		runMetaPath: path.join(oracleRoot, "reports", "oracle.run.json"),
		stderrPath: path.join(oracleRoot, "reports", "oracle.stderr.log"),
		upstreamDir: path.join(repoRoot, UPSTREAM_REL),
	};
}

function sha256(value) {
	return crypto.createHash("sha256").update(value).digest("hex");
}

function writeJson(file, value) {
	fs.mkdirSync(path.dirname(file), { recursive: true });
	fs.writeFileSync(file, `${JSON.stringify(value, null, 2)}\n`);
}

function readJson(file) {
	return JSON.parse(fs.readFileSync(file, "utf8"));
}

function toPosix(value) {
	return String(value).replace(/\\/g, "/");
}

function short(text, limit = 600) {
	const value = String(text ?? "").trim();
	return value.length > limit ? `${value.slice(0, limit)}…` : value;
}

// ---------------------------------------------------------------------------
// git reads (never writes the upstream checkout)
// ---------------------------------------------------------------------------

function gitRaw(upstreamDir, args, encoding = "utf8") {
	const result = spawnSync("git", ["-C", upstreamDir, ...args], {
		encoding,
		maxBuffer: 256 * 1024 * 1024,
		windowsHide: true,
	});
	return {
		error: result.error,
		ok: !result.error && result.status === 0,
		status: result.status,
		stderr: result.stderr,
		stdout: result.stdout,
	};
}

function gitText(upstreamDir, args) {
	const result = gitRaw(upstreamDir, args, "utf8");
	if (!result.ok) {
		const detail =
			result.error?.message ?? short(String(result.stderr ?? ""));
		throw new OracleError(
			`git ${args.join(" ")} failed in ${upstreamDir}: ${detail}`,
		);
	}
	return String(result.stdout);
}

function gitShowBuffer(upstreamDir, commit, relPath) {
	const result = gitRaw(
		upstreamDir,
		["show", `${commit}:${relPath}`],
		"buffer",
	);
	if (!result.ok) {
		const detail =
			result.error?.message ?? short(String(result.stderr ?? ""));
		throw new OracleError(
			`cannot read pinned blob ${commit}:${relPath}: ${detail}`,
		);
	}
	return Buffer.isBuffer(result.stdout)
		? result.stdout
		: Buffer.from(result.stdout);
}

function gitBlobExists(upstreamDir, commit, relPath) {
	return gitRaw(upstreamDir, ["cat-file", "-e", `${commit}:${relPath}`]).ok;
}

function gitFixtureFiles(upstreamDir, commit) {
	const result = gitRaw(upstreamDir, [
		"ls-tree",
		"-r",
		"-z",
		"--name-only",
		commit,
		"--",
		FIXTURE_PREFIX,
	]);
	if (!result.ok) {
		const detail =
			result.error?.message ?? short(String(result.stderr ?? ""));
		throw new OracleError(`cannot list pinned fixtures: ${detail}`);
	}
	return String(result.stdout)
		.split("\0")
		.map((line) => line.trim())
		.filter(Boolean);
}

// ---------------------------------------------------------------------------
// pins and prerequisites
// ---------------------------------------------------------------------------

export function validateUpstreamPins(pkg, remotePkg, nvmrc) {
	const errors = [];
	const native = pkg?.nativeBuild ?? {};
	const remoteNative = remotePkg?.nativeBuild ?? {};
	const expect = (actual, expected, label) => {
		if (actual !== expected) {
			errors.push(
				`${label} is ${JSON.stringify(actual)}; oracle pins ${JSON.stringify(expected)}`,
			);
		}
	};
	expect(pkg?.name, "code-oss-dev", "upstream package name");
	expect(pkg?.version, ORACLE_PINS.upstreamVersion, "upstream version");
	expect(
		pkg?.packageManager,
		`pnpm@${ORACLE_PINS.pnpm}`,
		"upstream packageManager",
	);
	expect(native.runtime, "electron", "nativeBuild.runtime");
	expect(
		native.target,
		ORACLE_PINS.electronVersion,
		"nativeBuild.target (Electron)",
	);
	expect(
		native.msBuildId,
		ORACLE_PINS.electronMsBuildId,
		"nativeBuild.msBuildId",
	);
	expect(native.disturl, ORACLE_PINS.electronDistUrl, "nativeBuild.disturl");
	expect(native.buildFromSource, true, "nativeBuild.buildFromSource");
	expect(remoteNative.runtime, "node", "remote nativeBuild.runtime");
	expect(
		remoteNative.target,
		ORACLE_PINS.nodeVersion,
		"remote nativeBuild.target (Node)",
	);
	expect(String(nvmrc ?? "").trim(), ORACLE_PINS.nodeVersion, ".nvmrc");
	return {
		errors,
		ok: errors.length === 0,
		pins: {
			electronBuildFromSource: native.buildFromSource ?? null,
			electronDistUrl: native.disturl ?? null,
			electronMsBuildId: native.msBuildId ?? null,
			electronVersion: native.target ?? null,
			nodeMsBuildId: remoteNative.msBuildId ?? null,
			nodeVersion: remoteNative.target ?? null,
			nvmrc: String(nvmrc ?? "").trim(),
			packageManager: pkg?.packageManager ?? null,
			upstreamVersion: pkg?.version ?? null,
		},
	};
}

export function readUpstreamState(upstreamDir) {
	const errors = [];
	const state = {
		commit: null,
		dirty: [],
		errors,
		fixtures: [],
		ok: false,
		pins: null,
		runnerFiles: [],
	};
	if (!fs.existsSync(upstreamDir)) {
		errors.push(`upstream checkout not found at ${upstreamDir}`);
		return state;
	}
	try {
		state.commit = gitText(upstreamDir, ["rev-parse", "HEAD"]).trim();
		const status = gitText(upstreamDir, ["status", "--porcelain"]);
		state.dirty = status
			.split(/\r?\n/)
			.map((line) => line.trim())
			.filter(Boolean);
		const pkg = JSON.parse(
			gitShowBuffer(upstreamDir, state.commit, "package.json").toString(
				"utf8",
			),
		);
		const remotePkg = JSON.parse(
			gitShowBuffer(
				upstreamDir,
				state.commit,
				"remote/package.json",
			).toString("utf8"),
		);
		const nvmrc = gitShowBuffer(
			upstreamDir,
			state.commit,
			".nvmrc",
		).toString("utf8");
		const pinState = validateUpstreamPins(pkg, remotePkg, nvmrc);
		state.pins = pinState.pins;
		errors.push(...pinState.errors);
		for (const rel of RUNNER_FILES) {
			if (gitBlobExists(upstreamDir, state.commit, rel)) {
				state.runnerFiles.push(rel);
			} else {
				errors.push(
					`pinned upstream commit ${state.commit.slice(0, 12)} lacks runner file ${rel}`,
				);
			}
		}
		try {
			state.fixtures = gitFixtureFiles(upstreamDir, state.commit);
		} catch (error) {
			errors.push(error.message);
		}
		if (state.fixtures.length === 0) {
			errors.push(
				`pinned upstream commit ${state.commit.slice(0, 12)} has no ${FIXTURE_PREFIX} files`,
			);
		}
	} catch (error) {
		errors.push(error.message);
	}
	state.ok = errors.length === 0;
	return state;
}

export function electronBinaryPath(installDir, platform = process.platform) {
	const electronDir = path.join(installDir, "node_modules", "electron");
	let relative =
		platform === "win32"
			? "electron.exe"
			: platform === "darwin"
				? "Electron.app/Contents/MacOS/Electron"
				: "electron";
	try {
		const fromPackage = fs
			.readFileSync(path.join(electronDir, "path.txt"), "utf8")
			.trim();
		if (fromPackage) {
			relative = fromPackage;
		}
	} catch {
		// The npm package writes path.txt on install; the platform default is the fallback.
	}
	return path.join(electronDir, "dist", ...relative.split("/"));
}

export function inspectInstall(paths, platform = process.platform) {
	const errors = [];
	const installManifest = path.join(paths.installDir, "package.json");
	const nodeModules = path.join(paths.installDir, "node_modules");
	const result = { binaryPath: null, errors, installed: false, ok: false };
	if (!fs.existsSync(installManifest) || !fs.existsSync(nodeModules)) {
		errors.push(
			`oracle dependencies are not installed at ${paths.installDir}; run \`node Script/Test/ElectronOracle.mjs install\``,
		);
		return result;
	}
	result.installed = true;
	try {
		const pkg = readJson(installManifest);
		if (pkg?.dependencies?.electron !== ORACLE_PINS.electronVersion) {
			errors.push(
				`oracle install pins electron ${JSON.stringify(pkg?.dependencies?.electron)}; expected ${ORACLE_PINS.electronVersion}`,
			);
		}
	} catch (error) {
		errors.push(`cannot read ${installManifest}: ${error.message}`);
	}
	const wrong = [];
	for (const [name, expected] of Object.entries(ORACLE_DEPENDENCIES)) {
		const depManifest = path.join(
			nodeModules,
			...name.split("/"),
			"package.json",
		);
		try {
			const version = readJson(depManifest).version;
			if (version !== expected) {
				wrong.push(`${name}@${version} (expected ${expected})`);
			}
		} catch {
			wrong.push(`${name} (missing)`);
		}
	}
	if (wrong.length > 0) {
		errors.push(
			`oracle dependencies missing or mismatched: ${wrong.join(", ")}`,
		);
	}
	const binary = electronBinaryPath(paths.installDir, platform);
	result.binaryPath = binary;
	if (!fs.existsSync(binary)) {
		errors.push(
			`Electron binary missing at ${binary}; run install (pnpm may have skipped Electron's postinstall)`,
		);
	} else {
		let installedVersion = null;
		try {
			installedVersion = fs
				.readFileSync(
					path.join(
						paths.installDir,
						"node_modules",
						"electron",
						"dist",
						"version",
					),
					"utf8",
				)
				.trim()
				.replace(/^v/, "");
		} catch {
			try {
				installedVersion = readJson(
					path.join(
						paths.installDir,
						"node_modules",
						"electron",
						"package.json",
					),
				).version;
			} catch {
				// Reported below as an unknown version.
			}
		}
		if (installedVersion !== ORACLE_PINS.electronVersion) {
			errors.push(
				`installed Electron version is ${JSON.stringify(installedVersion)}; expected ${ORACLE_PINS.electronVersion}`,
			);
		}
	}
	result.ok = errors.length === 0;
	return result;
}

export function resolveLandOut(landOut) {
	if (!landOut) {
		return null;
	}
	const absolute = path.resolve(landOut);
	if (
		fs.existsSync(path.join(absolute, "vs", "land-test", "manifest.json"))
	) {
		return absolute;
	}
	const nested = path.join(absolute, "out");
	if (fs.existsSync(path.join(nested, "vs", "land-test", "manifest.json"))) {
		return nested;
	}
	return absolute;
}

export function inspectLandOut(landOut) {
	const errors = [];
	const warnings = [];
	const result = {
		errors,
		manifest: null,
		manifestPath: null,
		metadata: {},
		missingBootstrap: [],
		missingModules: [],
		missingOptional: [],
		ok: false,
		outDir: null,
		treeDir: null,
		warnings,
	};
	if (!landOut) {
		errors.push(
			"--land-out <path> is required (the compiled Land `out` tree)",
		);
		return result;
	}
	const outDir = resolveLandOut(landOut);
	result.outDir = outDir;
	result.treeDir = path.dirname(outDir);
	result.manifestPath = path.join(outDir, "vs", "land-test", "manifest.json");
	if (!fs.existsSync(outDir)) {
		errors.push(
			`Land out not found: ${outDir} (build it with LandTestMode=1; a rebuilt Rest tree may not exist yet)`,
		);
		return result;
	}
	if (!fs.existsSync(result.manifestPath)) {
		errors.push(
			`Land test manifest missing: ${result.manifestPath}; build with LandTestMode=1 and LandTestRoots set`,
		);
	} else {
		try {
			result.manifest = parseManifest(
				fs.readFileSync(result.manifestPath, "utf8"),
				result.manifestPath,
			);
			for (const entry of result.manifest.modules) {
				if (!fs.existsSync(path.join(outDir, `${entry.module}.js`))) {
					result.missingModules.push(entry.module);
				}
			}
			if (result.missingModules.length > 0) {
				errors.push(
					`Land out is missing ${result.missingModules.length} compiled test module(s): ${result.missingModules.slice(0, 5).join(", ")}${result.missingModules.length > 5 ? ", …" : ""}`,
				);
			}
		} catch (error) {
			errors.push(`invalid Land test manifest: ${error.message}`);
		}
	}
	for (const rel of REQUIRED_BOOTSTRAP) {
		if (!fs.existsSync(path.join(outDir, rel))) {
			result.missingBootstrap.push(rel);
		}
	}
	if (result.missingBootstrap.length > 0) {
		errors.push(
			`Land out lacks required Electron-main bootstrap module(s): ${result.missingBootstrap.join(", ")}; the upstream runner cannot start without them`,
		);
	}
	for (const rel of OPTIONAL_BOOTSTRAP) {
		if (!fs.existsSync(path.join(outDir, rel))) {
			result.missingOptional.push(rel);
		}
	}
	if (result.missingOptional.length > 0) {
		warnings.push(
			`Land out lacks optional Electron-main module(s) needed only by some tests: ${result.missingOptional.join(", ")}`,
		);
	}
	for (const name of LAND_METADATA) {
		if (fs.existsSync(path.join(result.treeDir, name))) {
			result.metadata[name] = "land";
		} else {
			result.metadata[name] = "upstream-pin";
			warnings.push(
				`${name} is not beside the Land out tree; stage will copy the pinned upstream blob`,
			);
		}
	}
	result.ok = errors.length === 0;
	return result;
}

export function checkPrerequisites({
	repoRoot = DEFAULT_REPO_ROOT,
	landOut,
} = {}) {
	const paths = oraclePaths(repoRoot);
	const issues = [];
	const warnings = [];
	const upstream = readUpstreamState(paths.upstreamDir);
	for (const message of upstream.errors) {
		issues.push({ code: "upstream", message });
	}
	if (upstream.dirty?.length > 0) {
		warnings.push({
			code: "upstream-dirty",
			message: `upstream working tree has ${upstream.dirty.length} local change(s); runner blobs are read from commit ${upstream.commit.slice(0, 12)}, not the working tree`,
		});
	}
	const install = inspectInstall(paths);
	for (const message of install.errors) {
		issues.push({ code: "oracle-install", message });
	}
	const land = inspectLandOut(landOut);
	for (const message of land.errors) {
		issues.push({ code: "land-out", message });
	}
	for (const message of land.warnings) {
		warnings.push({ code: "land-out", message });
	}
	let receipt = null;
	try {
		receipt = fs.existsSync(paths.receiptPath)
			? readJson(paths.receiptPath)
			: null;
	} catch (error) {
		issues.push({
			code: "oracle-not-staged",
			message: `cannot read ${paths.receiptPath}: ${error.message}`,
		});
	}
	if (!receipt) {
		issues.push({
			code: "oracle-not-staged",
			message: `oracle root is not staged at ${paths.rootDir}; run stage after Land out exists`,
		});
	} else {
		if (upstream.commit && receipt.upstreamCommit !== upstream.commit) {
			issues.push({
				code: "oracle-staged-stale",
				message: `oracle was staged from ${String(receipt.upstreamCommit).slice(0, 12)} but upstream is ${upstream.commit.slice(0, 12)}; rerun stage`,
			});
		}
		if (
			receipt.pins?.electronVersion !== ORACLE_PINS.electronVersion ||
			receipt.pins?.electronMsBuildId !== ORACLE_PINS.electronMsBuildId
		) {
			issues.push({
				code: "oracle-staged-stale",
				message: `oracle receipt pins Electron ${JSON.stringify(receipt.pins?.electronVersion)}/${JSON.stringify(receipt.pins?.electronMsBuildId)}; expected ${ORACLE_PINS.electronVersion}/${ORACLE_PINS.electronMsBuildId}; rerun stage`,
			});
		}
		if (
			!fs.existsSync(
				path.join(
					paths.rootDir,
					"test",
					"unit",
					"electron",
					"index.js",
				),
			)
		) {
			issues.push({
				code: "oracle-not-staged",
				message: `staged runner missing at ${paths.rootDir}; rerun stage`,
			});
		}
		if (!fs.existsSync(path.join(paths.rootDir, "out"))) {
			issues.push({
				code: "oracle-not-staged",
				message: `staged out link missing at ${path.join(paths.rootDir, "out")}; rerun stage`,
			});
		}
		if (
			install.installed &&
			!fs.existsSync(path.join(paths.rootDir, "node_modules"))
		) {
			warnings.push({
				code: "oracle-staged-before-install",
				message:
					"staged root has no node_modules link; rerun stage now that install exists",
			});
		}
		if (
			land.outDir &&
			path.resolve(receipt.landOut) !== path.resolve(land.outDir)
		) {
			warnings.push({
				code: "oracle-staged-other-out",
				message: `oracle receipt points at ${receipt.landOut}, not ${land.outDir}; rerun stage with the current --land-out`,
			});
		}
	}
	return {
		info: {
			install: {
				binaryPath: install.binaryPath,
				installed: install.installed,
				ok: install.ok,
			},
			land: {
				manifestPath: land.manifestPath,
				metadata: land.metadata,
				missingBootstrap: land.missingBootstrap,
				missingModules: land.missingModules,
				missingOptional: land.missingOptional,
				modules: land.manifest?.modules.length ?? 0,
				ok: land.ok,
				outDir: land.outDir,
			},
			staged: receipt
				? {
						landOut: receipt.landOut,
						modules: receipt.modules?.length ?? 0,
						outMode: receipt.outMode,
						upstreamCommit: receipt.upstreamCommit,
					}
				: null,
			upstream: {
				commit: upstream.commit,
				dirty: upstream.dirty,
				fixtures: upstream.fixtures.length,
				pins: upstream.pins,
				runnerFiles: upstream.runnerFiles.length,
			},
		},
		issues,
		ok: issues.length === 0,
		warnings,
	};
}

// ---------------------------------------------------------------------------
// manifest -> runlist
// ---------------------------------------------------------------------------

export function deriveLayer(moduleId) {
	const segments = String(moduleId).split("/");
	const index = segments.indexOf("test");
	const next = index >= 0 ? (segments[index + 1] ?? "") : "";
	if (next === "common" || next === "browser" || next === "node") {
		return next;
	}
	return next.startsWith("electron") ? "electron" : "unknown";
}

export function normalizeModuleId(value) {
	let id = String(value ?? "")
		.trim()
		.replace(/\\/g, "/")
		.replace(/^\.\//, "")
		.replace(/^src\//, "");
	id = id.replace(/\.(ts|js)$/, "").replace(/\.(ts|js)$/, "");
	if (!/^vs\/[A-Za-z0-9_@./-]+$/.test(id)) {
		throw new OracleError(
			`invalid test module id ${JSON.stringify(value)}: expected vs/.../test/... without ..`,
		);
	}
	const segments = id.split("/");
	if (
		segments.some(
			(segment) => segment === "" || segment === "." || segment === "..",
		)
	) {
		throw new OracleError(
			`invalid test module id ${JSON.stringify(value)}: empty or traversal segment`,
		);
	}
	if (!segments.includes("test") && !segments.includes("tests")) {
		throw new OracleError(
			`invalid test module id ${JSON.stringify(value)}: expected a test or tests segment`,
		);
	}
	return id;
}

export function parseManifest(text, source = "<manifest>") {
	let doc;
	try {
		doc = JSON.parse(String(text));
	} catch (error) {
		throw new OracleError(`${source}: invalid JSON: ${error.message}`);
	}
	if (!doc || typeof doc !== "object" || Array.isArray(doc)) {
		throw new OracleError(`${source}: manifest must be an object`);
	}
	const schema = Number(doc.schema ?? 1);
	if (!Number.isInteger(schema) || schema < 1 || schema > 2) {
		throw new OracleError(
			`${source}: unsupported manifest schema ${JSON.stringify(doc.schema)}`,
		);
	}
	const rawModules = Array.isArray(doc.modules)
		? doc.modules
		: Array.isArray(doc.testModules)
			? doc.testModules
			: null;
	if (!rawModules) {
		throw new OracleError(`${source}: manifest has no modules array`);
	}
	const modules = [];
	const seen = new Set();
	for (const entry of rawModules) {
		const raw =
			typeof entry === "string"
				? entry
				: (entry?.module ??
					entry?.id ??
					entry?.moduleId ??
					entry?.path);
		if (typeof raw !== "string") {
			throw new OracleError(
				`${source}: manifest module entry has no module id`,
			);
		}
		const moduleId = normalizeModuleId(raw);
		if (seen.has(moduleId)) {
			continue;
		}
		seen.add(moduleId);
		modules.push({
			kind:
				typeof entry === "object" && typeof entry.kind === "string"
					? entry.kind
					: "test",
			layer:
				typeof entry === "object" && typeof entry.layer === "string"
					? entry.layer
					: deriveLayer(moduleId),
			module: moduleId,
		});
	}
	if (modules.length === 0) {
		throw new OracleError(`${source}: manifest lists no modules`);
	}
	return {
		generator: typeof doc.generator === "string" ? doc.generator : null,
		harness: Array.isArray(doc.harness) ? doc.harness : [],
		modules,
		roots: Array.isArray(doc.roots) ? doc.roots : [],
		schema,
	};
}

export function readManifestFile(file) {
	return parseManifest(fs.readFileSync(file, "utf8"), file);
}

export function buildRunList(manifestOrText, source = "<manifest>") {
	const manifest =
		typeof manifestOrText === "string"
			? parseManifest(manifestOrText, source)
			: manifestOrText;
	if (!manifest || !Array.isArray(manifest.modules)) {
		throw new OracleError(
			"buildRunList: expected a parsed manifest with modules",
		);
	}
	const lines = manifest.modules.map((entry) => {
		const moduleId = normalizeModuleId(
			typeof entry === "string" ? entry : entry.module,
		);
		return `${moduleId}.js`;
	});
	return {
		lines,
		modules: lines.map((line) => line.replace(/\.js$/, "")),
		text: `${lines.join("\n")}\n`,
	};
}

// ---------------------------------------------------------------------------
// normalization
// ---------------------------------------------------------------------------

export function canonicalErrorMessage(message) {
	const firstLine =
		String(message ?? "")
			.replace(/\r/g, "")
			.split("\n")
			.map((line) => line.trim())
			.find(Boolean) ?? "";
	return firstLine.replace(/\\/g, "/").replace(/\s+/g, " ").trim();
}

export function normalizeError(error) {
	if (error && typeof error === "object") {
		let name = error.name ? String(error.name) : null;
		const code =
			error.code === undefined || error.code === null
				? null
				: String(error.code);
		let message = canonicalErrorMessage(error.message ?? "");
		if (!name) {
			const match =
				/^([A-Za-z_$][\w$]*(?:Error|Exception)?):\s*(.*)$/.exec(
					message,
				);
			name = match ? match[1] : "Error";
			message = match ? canonicalErrorMessage(match[2]) : message;
		}
		const stack = error.stack
			? String(error.stack).split("\n").slice(0, 8).join("\n")
			: null;
		return { code, message, name, signature: `${name}: ${message}`, stack };
	}
	const text = String(error ?? "")
		.replace(/\r/g, "")
		.trim();
	const firstLine =
		text
			.split("\n")
			.map((line) => line.trim())
			.find(Boolean) ?? "";
	const match = /^([A-Za-z_$][\w$]*(?:Error|Exception)?):\s*(.*)$/.exec(
		firstLine,
	);
	const name = match ? match[1] : "Error";
	const message = canonicalErrorMessage(match ? match[2] : firstLine);
	return {
		code: null,
		message,
		name,
		signature: `${name}: ${message}`,
		stack: text ? text.split("\n").slice(0, 8).join("\n") : null,
	};
}

export function moduleFromFile(file, { landOut, oracleRoot } = {}) {
	if (!file) {
		return null;
	}
	let value = String(file);
	if (value.startsWith("file://")) {
		try {
			value = fileURLToPath(value);
		} catch {
			// Keep the raw value and let the slash normalization below handle it.
		}
	}
	let p = toPosix(value);
	const candidates = [];
	if (landOut) {
		candidates.push(toPosix(path.resolve(landOut)));
	}
	if (oracleRoot) {
		candidates.push(toPosix(path.resolve(oracleRoot, "out")));
	}
	let relative = p;
	for (const candidate of candidates) {
		const prefix = candidate.replace(/\/+$/, "");
		if (p.toLowerCase().startsWith(`${prefix.toLowerCase()}/`)) {
			relative = p.slice(prefix.length + 1);
			break;
		}
	}
	if (!relative.startsWith("vs/")) {
		const nested = relative.indexOf("/out/vs/");
		if (nested >= 0) {
			relative = relative.slice(nested + "/out/".length);
		} else if (relative.startsWith("out/vs/")) {
			relative = relative.slice("out/".length);
		} else {
			const index = relative.indexOf("/vs/");
			if (index >= 0) {
				relative = relative.slice(index + 1);
			}
		}
	}
	if (!relative.startsWith("vs/")) {
		return null;
	}
	return relative.replace(/\.js$/, "");
}

function finalizeModule(record) {
	const failures = record.cases.filter(
		(entry) => entry.state === "failed" || entry.state === "errored",
	);
	const hadFailure = record.failed > 0 || failures.length > 0;
	record.failed = Math.max(record.failed, failures.length);
	if (record.state !== "errored") {
		record.state =
			hadFailure || record.state === "failed"
				? "failed"
				: record.cases.length === 0 &&
					  record.passed === 0 &&
					  record.pending === 0
					? "missing"
					: record.passed === 0 && record.pending > 0
						? "pending"
						: "passed";
	}
	record.cases.sort((a, b) => a.key.localeCompare(b.key));
	return record;
}

function newModuleRecord(moduleId, layer) {
	return {
		cases: [],
		failed: 0,
		layer: layer ?? deriveLayer(moduleId),
		module: moduleId,
		passed: 0,
		pending: 0,
		state: "missing",
	};
}

function addCase(record, state, fullTitle, title, error, duration) {
	const entry = {
		duration: typeof duration === "number" ? duration : null,
		error:
			state === "failed" || state === "errored"
				? normalizeError(error)
				: null,
		fullTitle,
		key: `${record.module}::${fullTitle}`,
		module: record.module,
		state,
		title: title ?? fullTitle,
	};
	record.cases.push(entry);
	if (state === "passed") {
		record.passed += 1;
	} else if (state === "pending") {
		record.pending += 1;
	} else if (state === "failed") {
		record.failed += 1;
	} else if (state === "errored") {
		record.failed += 1;
	}
	return entry;
}

function finalizeReport(arm, modules, expectedModules) {
	const ordered = {};
	for (const moduleId of [
		...new Set([...(expectedModules ?? []), ...Object.keys(modules)]),
	].sort()) {
		if (modules[moduleId]) {
			ordered[moduleId] = modules[moduleId];
		}
	}
	return {
		arm,
		cases: Object.values(ordered).flatMap((record) => record.cases),
		expectedModules: [...new Set(expectedModules ?? [])].sort(),
		generatedAt: new Date().toISOString(),
		modules: ordered,
		schema: REPORT_SCHEMA,
	};
}

/**
 * Normalize upstream Mocha JSON (`--reporter json`) into the shared report.
 * `manifestModules` seeds expected modules so a module with no cases is
 * reported as `missing` rather than silently absent.
 */
export function normalizeOracleReport(
	raw,
	{ landOut, oracleRoot, manifestModules = [] } = {},
) {
	if (!raw || typeof raw !== "object") {
		throw new OracleError(
			"normalizeOracleReport: expected a Mocha JSON object",
		);
	}
	const modules = {};
	for (const moduleId of manifestModules) {
		const id = normalizeModuleId(moduleId);
		modules[id] = newModuleRecord(id);
	}
	const getModule = (moduleId) => {
		if (!modules[moduleId]) {
			modules[moduleId] = newModuleRecord(moduleId);
		}
		return modules[moduleId];
	};
	const add = (entry, state) => {
		if (!entry || typeof entry !== "object") {
			return;
		}
		const moduleId =
			moduleFromFile(entry.file, { landOut, oracleRoot }) ?? "(unknown)";
		const record = getModule(moduleId);
		const fullTitle = String(
			entry.fullTitle || entry.full_title || entry.title || "(untitled)",
		);
		addCase(
			record,
			state,
			fullTitle,
			entry.title,
			entry.err ?? entry.error,
			entry.duration,
		);
	};
	for (const entry of raw.passes ?? []) {
		add(entry, "passed");
	}
	for (const entry of raw.failures ?? []) {
		add(entry, "failed");
	}
	for (const entry of raw.pending ?? []) {
		add(entry, "pending");
	}
	for (const moduleId of Object.keys(modules)) {
		finalizeModule(modules[moduleId]);
	}
	return finalizeReport("electron-oracle", modules, manifestModules);
}

/** Normalize one or more Land harness reports (array, `{modules}`, or single). */
export function normalizeLandReports(input) {
	let reports = input;
	if (!Array.isArray(reports)) {
		if (reports && Array.isArray(reports.modules)) {
			reports = reports.modules;
		} else if (reports && Array.isArray(reports.reports)) {
			reports = reports.reports;
		} else if (
			reports &&
			typeof reports === "object" &&
			"module" in reports
		) {
			reports = [reports];
		} else {
			throw new OracleError(
				"normalizeLandReports: expected a Land module report, an array, or {modules:[...]}",
			);
		}
	}
	const modules = {};
	const expected = [];
	for (const raw of reports) {
		if (!raw || typeof raw !== "object" || typeof raw.module !== "string") {
			throw new OracleError(
				"normalizeLandReports: every report needs a module string",
			);
		}
		const moduleId = normalizeModuleId(raw.module);
		expected.push(moduleId);
		const record =
			modules[moduleId] ?? newModuleRecord(moduleId, raw.layer);
		record.passed = Math.max(record.passed, Number(raw.passed ?? 0) || 0);
		record.failed = Math.max(record.failed, Number(raw.failed ?? 0) || 0);
		record.pending = Math.max(
			record.pending,
			Number(raw.pending ?? 0) || 0,
		);
		record.state = raw.state ?? record.state;
		if (raw.error) {
			record.error = String(raw.error);
			addCase(
				record,
				"errored",
				"(module error)",
				"(module error)",
				raw.error,
			);
			record.state = "errored";
		}
		for (const failure of raw.failures ?? []) {
			if (!failure || typeof failure !== "object") {
				continue;
			}
			const fullTitle = String(
				failure.full_title ??
					failure.fullTitle ??
					([failure.suite, failure.title].filter(Boolean).join(" ") ||
						failure.title ||
						"(failure)"),
			);
			addCase(
				record,
				"failed",
				fullTitle,
				failure.title,
				failure.error ?? {
					code: failure.code,
					message: failure.message,
					name: failure.name,
					stack: failure.stack,
				},
				failure.duration ?? failure.duration_ms,
			);
		}
		modules[moduleId] = record;
	}
	for (const moduleId of Object.keys(modules)) {
		const record = modules[moduleId];
		if (record.state === "errored") {
			record.failed = Math.max(record.failed, 1);
		} else {
			finalizeModule(record);
		}
		const rawState = reports.find(
			(entry) => normalizeModuleId(entry.module) === moduleId,
		)?.state;
		if (rawState === "not_applicable") {
			record.state = "not_applicable";
		}
		record.cases.sort((a, b) => a.key.localeCompare(b.key));
	}
	return finalizeReport("land", modules, expected);
}

// ---------------------------------------------------------------------------
// diff
// ---------------------------------------------------------------------------

function failureSignatureSet(record) {
	return new Set(
		(record?.cases ?? [])
			.filter(
				(entry) =>
					entry.state === "failed" || entry.state === "errored",
			)
			.map(
				(entry) =>
					`${entry.fullTitle}\u0000${entry.error?.signature ?? ""}`,
			),
	);
}

function sameSet(a, b) {
	if (a.size !== b.size) {
		return false;
	}
	for (const value of a) {
		if (!b.has(value)) {
			return false;
		}
	}
	return true;
}

function isFailed(record) {
	return (
		Boolean(record) &&
		(record.failed > 0 ||
			record.state === "failed" ||
			record.state === "errored")
	);
}

function moduleSummary(record) {
	if (!record) {
		return null;
	}
	return {
		failed: record.failed,
		passed: record.passed,
		pending: record.pending,
		state: record.state,
	};
}

function classifyModule(oracleRecord, landRecord) {
	if (!oracleRecord || oracleRecord.state === "missing") {
		return {
			category: "oracle-not-run",
			reason: "module has no oracle result",
		};
	}
	if (
		!landRecord ||
		landRecord.state === "missing" ||
		landRecord.state === "not_applicable"
	) {
		return {
			category: "land-not-run",
			reason: "module has no Land result",
		};
	}
	const oFail = isFailed(oracleRecord);
	const lFail = isFailed(landRecord);
	if (oFail && lFail) {
		const same = sameSet(
			failureSignatureSet(oracleRecord),
			failureSignatureSet(landRecord),
		);
		return same
			? {
					category: "shared-candidate",
					reason: "both arms fail the same test(s) with the same error signature",
				}
			: {
					category: "divergent-failure",
					reason: "both arms fail, but the failing tests or error signatures differ",
				};
	}
	if (!oFail && lFail) {
		return {
			category: "land-divergence",
			reason: "oracle passes, Land fails",
		};
	}
	if (oFail && !lFail) {
		return {
			category: "oracle-only",
			reason: "oracle fails, Land passes; likely oracle environment/dependency gap or Land masking",
		};
	}
	const oPending =
		oracleRecord.state === "pending" || oracleRecord.pending > 0;
	const lPending = landRecord.state === "pending" || landRecord.pending > 0;
	if (oPending !== lPending || oracleRecord.pending !== landRecord.pending) {
		return {
			category: "filter-or-support",
			reason: "pending/skip counts differ between arms",
		};
	}
	if (oracleRecord.passed !== landRecord.passed) {
		return {
			category: "coverage-mismatch",
			reason: `both pass, but passed counts differ (oracle ${oracleRecord.passed}, Land ${landRecord.passed})`,
		};
	}
	return {
		category: "agree-pass",
		reason: "both arms pass with equal counts",
	};
}

/**
 * Compare normalized reports. Returns category counts, per-module results and
 * per-failing-case results. Categories are deliberately diagnostic, not
 * verdicts about product ownership.
 */
export function diffReports(oracle, land, { manifestModules = [] } = {}) {
	if (!oracle || oracle.schema !== REPORT_SCHEMA || !oracle.modules) {
		throw new OracleError(
			"diffReports: oracle must be a normalized report",
		);
	}
	if (!land || land.schema !== REPORT_SCHEMA || !land.modules) {
		throw new OracleError("diffReports: land must be a normalized report");
	}
	const expected = [
		...new Set([
			...(manifestModules ?? []),
			...(oracle.expectedModules ?? []),
			...Object.keys(oracle.modules),
			...Object.keys(land.modules),
		]),
	].sort();
	const categories = Object.fromEntries(
		DIFF_CATEGORIES.map((category) => [category, 0]),
	);
	const modules = [];
	const cases = [];
	for (const moduleId of expected) {
		const oracleRecord = oracle.modules[moduleId];
		const landRecord = land.modules[moduleId];
		const verdict = classifyModule(oracleRecord, landRecord);
		categories[verdict.category] += 1;
		const moduleCases = [];
		const oracleCases = new Map(
			(oracleRecord?.cases ?? []).map((entry) => [entry.key, entry]),
		);
		const landCases = new Map(
			(landRecord?.cases ?? []).map((entry) => [entry.key, entry]),
		);
		const keys = new Set();
		for (const entry of oracleRecord?.cases ?? []) {
			if (
				entry.state === "failed" ||
				entry.state === "errored" ||
				entry.state === "pending"
			) {
				keys.add(entry.key);
			}
		}
		for (const entry of landRecord?.cases ?? []) {
			if (entry.state === "failed" || entry.state === "errored") {
				keys.add(entry.key);
			}
		}
		for (const key of [...keys].sort()) {
			const oracleCase = oracleCases.get(key);
			const landCase = landCases.get(key);
			const oracleCaseFailed =
				Boolean(oracleCase) &&
				(oracleCase.state === "failed" ||
					oracleCase.state === "errored");
			const landCaseFailed =
				Boolean(landCase) &&
				(landCase.state === "failed" || landCase.state === "errored");
			let caseVerdict = null;
			if (oracleCaseFailed && landCaseFailed) {
				caseVerdict =
					oracleCase.error?.signature === landCase.error?.signature
						? {
								category: "shared-candidate",
								reason: "same test fails in both arms with the same signature",
							}
						: {
								category: "divergent-failure",
								reason: "same test fails in both arms with different signatures",
							};
			} else if (landCaseFailed && oracleCase) {
				// Land only lists failures, so a present oracle case that is not a
				// failure means the oracle passed or skipped this test.
				caseVerdict = {
					category: "land-divergence",
					reason: "Land fails a test the oracle passed or skipped",
				};
			} else if (landCaseFailed && !oracleCase) {
				if (!oracleRecord || oracleRecord.state === "missing") {
					caseVerdict = {
						category: "oracle-not-run",
						reason: "oracle has no result for the module",
					};
				} else if (isFailed(oracleRecord)) {
					caseVerdict = {
						category: "divergent-failure",
						reason: "Land fails a test the oracle did not report",
					};
				} else {
					caseVerdict = {
						category: "land-divergence",
						reason: "Land fails a test the oracle passed or skipped",
					};
				}
			} else if (oracleCaseFailed && !landCase) {
				if (
					!landRecord ||
					landRecord.state === "missing" ||
					landRecord.state === "not_applicable"
				) {
					caseVerdict = {
						category: "land-not-run",
						reason: "Land has no result for the module",
					};
				} else {
					caseVerdict = {
						category: "oracle-only",
						reason: "oracle fails this test; Land does not report a failure for it",
					};
				}
			}
			if (!caseVerdict) {
				continue;
			}
			const entry = {
				category: caseVerdict.category,
				fullTitle: oracleCase?.fullTitle ?? landCase?.fullTitle ?? key,
				key,
				land: landCase
					? {
							error: landCase.error?.signature ?? null,
							state: landCase.state,
						}
					: null,
				module: moduleId,
				oracle: oracleCase
					? {
							error: oracleCase.error?.signature ?? null,
							state: oracleCase.state,
						}
					: null,
				reason: caseVerdict.reason,
			};
			moduleCases.push(entry);
			cases.push(entry);
		}
		modules.push({
			cases: moduleCases,
			category: verdict.category,
			land: moduleSummary(landRecord),
			module: moduleId,
			oracle: moduleSummary(oracleRecord),
			reason: verdict.reason,
		});
	}
	return {
		cases,
		categories,
		generatedAt: new Date().toISOString(),
		modules,
		schema: DIFF_SCHEMA,
	};
}

// ---------------------------------------------------------------------------
// install
// ---------------------------------------------------------------------------

export function oracleInstallManifest() {
	return {
		dependencies: {
			electron: ORACLE_PINS.electronVersion,
			...ORACLE_DEPENDENCIES,
		},
		description:
			"Disposable oracle-only dependencies for Script/Test/ElectronOracle.mjs; never part of Land.",
		name: "land-electron-oracle-install",
		pnpm: { onlyBuiltDependencies: ["electron"] },
		private: true,
		version: "1.0.0",
	};
}

export function installOracle({
	repoRoot = DEFAULT_REPO_ROOT,
	dryRun = false,
	offline = false,
	env = process.env,
} = {}) {
	const paths = oraclePaths(repoRoot);
	const upstream = readUpstreamState(paths.upstreamDir);
	if (!upstream.ok) {
		throw new OracleError(
			`cannot install oracle: upstream pin validation failed:\n - ${upstream.errors.join("\n - ")}`,
		);
	}
	const manifest = oracleInstallManifest();
	fs.mkdirSync(paths.installDir, { recursive: true });
	writeJson(path.join(paths.installDir, "package.json"), manifest);
	const args = [
		"install",
		"--ignore-workspace",
		"--allow-build=electron",
		"--allow-build=@vscode/windows-ca-certs",
	];
	if (offline) {
		args.push("--offline");
	}
	const command = `pnpm ${args.join(" ")}`;
	if (dryRun) {
		return {
			command,
			dryRun: true,
			installDir: paths.installDir,
			manifest,
		};
	}
	const childEnv = {
		...env,
		ELECTRON_CACHE: path.join(paths.cacheDir, "electron"),
		electron_config_cache: path.join(paths.cacheDir, "electron"),
		npm_config_cache: path.join(paths.cacheDir, "npm"),
	};
	const result = spawnSync("pnpm", args, {
		cwd: paths.installDir,
		env: childEnv,
		shell: process.platform === "win32",
		stdio: "inherit",
		windowsHide: true,
	});
	if (result.error) {
		throw new OracleError(
			`pnpm install failed to start: ${result.error.message}`,
		);
	}
	if (result.status !== 0) {
		throw new OracleError(
			`pnpm install exited with status ${result.status}`,
		);
	}
	const electronBinary = electronBinaryPath(paths.installDir);
	const electronInstaller = path.join(
		paths.installDir,
		"node_modules",
		"electron",
		"install.js",
	);
	if (!fs.existsSync(electronBinary) && fs.existsSync(electronInstaller)) {
		const download = spawnSync(process.execPath, [electronInstaller], {
			cwd: paths.installDir,
			env: childEnv,
			stdio: "inherit",
			windowsHide: true,
		});
		if (download.error) {
			throw new OracleError(
				`Electron binary installer failed to start: ${download.error.message}`,
			);
		}
		if (download.status !== 0) {
			throw new OracleError(
				`Electron binary installer exited with status ${download.status}`,
			);
		}
	}
	const install = inspectInstall(paths);
	if (!install.ok) {
		throw new OracleError(
			`install finished but the oracle is not ready:\n - ${install.errors.join("\n - ")}`,
		);
	}
	return {
		binaryPath: install.binaryPath,
		command,
		dryRun: false,
		installDir: paths.installDir,
		manifest,
	};
}

// ---------------------------------------------------------------------------
// stage
// ---------------------------------------------------------------------------

function safeRemoveOracleRoot(rootDir, oracleRoot) {
	const relative = path.relative(oracleRoot, rootDir);
	if (!relative || relative.startsWith("..") || path.isAbsolute(relative)) {
		throw new OracleError(
			`refusing to remove ${rootDir}: not inside ${oracleRoot}`,
		);
	}
	if (!fs.existsSync(rootDir)) {
		return;
	}
	for (const name of ["out", "node_modules"]) {
		const link = path.join(rootDir, name);
		try {
			if (fs.lstatSync(link).isSymbolicLink()) {
				try {
					fs.unlinkSync(link);
				} catch {
					fs.rmdirSync(link);
				}
			}
		} catch {
			// Missing links are fine; a real directory is removed with rootDir below.
		}
	}
	fs.rmSync(rootDir, { force: true, recursive: true });
}

/**
 * Build a disposable oracle root. Runner files come from pinned git blobs,
 * `root/out` points at Land's compiled out tree (junction/symlink, or a safe
 * copy with `copyOut`), and `run/runlist.txt` is derived from the staged
 * manifest. The upstream checkout is read-only.
 */
export function stageOracleRoot({
	repoRoot = DEFAULT_REPO_ROOT,
	landOut,
	copyOut = false,
	upstreamDir,
} = {}) {
	const paths = oraclePaths(repoRoot);
	const sourceUpstream = upstreamDir ?? paths.upstreamDir;
	const upstream = readUpstreamState(sourceUpstream);
	if (!upstream.ok) {
		throw new OracleError(
			`cannot stage oracle: upstream pin validation failed:\n - ${upstream.errors.join("\n - ")}`,
		);
	}
	const land = inspectLandOut(landOut);
	if (!land.ok) {
		throw new OracleError(
			`cannot stage oracle: Land out is not ready:\n - ${land.errors.join("\n - ")}`,
		);
	}
	const warnings = [...land.warnings];
	safeRemoveOracleRoot(paths.rootDir, paths.oracleRoot);
	fs.mkdirSync(paths.rootDir, { recursive: true });
	const runnerHashes = {};
	for (const rel of [...RUNNER_FILES, ...upstream.fixtures]) {
		const blob = gitShowBuffer(sourceUpstream, upstream.commit, rel);
		const destination = path.join(paths.rootDir, ...rel.split("/"));
		fs.mkdirSync(path.dirname(destination), { recursive: true });
		fs.writeFileSync(destination, blob);
		runnerHashes[rel] = sha256(blob);
	}
	const provenance = {};
	for (const name of LAND_METADATA) {
		const fromLand = path.join(land.treeDir, name);
		const destination = path.join(paths.rootDir, name);
		fs.mkdirSync(path.dirname(destination), { recursive: true });
		if (fs.existsSync(fromLand)) {
			fs.copyFileSync(fromLand, destination);
			provenance[name] = "land";
		} else {
			fs.writeFileSync(
				destination,
				gitShowBuffer(sourceUpstream, upstream.commit, name),
			);
			provenance[name] = `upstream-pin@${upstream.commit.slice(0, 12)}`;
			warnings.push(
				`${name} copied from pinned upstream; Land tree had no copy`,
			);
		}
	}
	const rootOut = path.join(paths.rootDir, "out");
	let outMode;
	if (copyOut) {
		fs.cpSync(land.outDir, rootOut, { recursive: true });
		outMode = "copy";
	} else {
		try {
			fs.symlinkSync(
				land.outDir,
				rootOut,
				process.platform === "win32" ? "junction" : "dir",
			);
			outMode = process.platform === "win32" ? "junction" : "symlink";
		} catch (error) {
			throw new OracleError(
				`cannot link Land out at ${rootOut}: ${error.message}; rerun stage with --copy-out`,
			);
		}
	}
	let nodeModulesMode = "absent";
	const installNodeModules = path.join(paths.installDir, "node_modules");
	if (fs.existsSync(installNodeModules)) {
		try {
			fs.symlinkSync(
				installNodeModules,
				path.join(paths.rootDir, "node_modules"),
				process.platform === "win32" ? "junction" : "dir",
			);
			nodeModulesMode = "linked";
		} catch (error) {
			warnings.push(
				`could not link oracle node_modules: ${error.message}`,
			);
		}
	} else {
		warnings.push(
			"oracle dependencies are not installed; run install before run",
		);
	}
	const runList = buildRunList(land.manifest);
	fs.mkdirSync(paths.runDir, { recursive: true });
	fs.writeFileSync(paths.runListPath, runList.text);
	const receipt = {
		generatedAt: new Date().toISOString(),
		landOut: land.outDir,
		manifestPath: land.manifestPath,
		manifestSha256: sha256(fs.readFileSync(land.manifestPath)),
		metadata: provenance,
		modules: land.manifest.modules.map((entry) => entry.module),
		nodeModulesMode,
		outMode,
		pins: upstream.pins,
		runListPath: paths.runListPath,
		runnerHashes,
		schema: RECEIPT_SCHEMA,
		upstreamCommit: upstream.commit,
		upstreamDirty: upstream.dirty,
		warnings,
	};
	writeJson(paths.receiptPath, receipt);
	return receipt;
}

// ---------------------------------------------------------------------------
// run
// ---------------------------------------------------------------------------

export function extractMochaJson(stdout) {
	const text = String(stdout ?? "");
	const starts = [];
	for (
		let index = text.indexOf("{");
		index !== -1;
		index = text.indexOf("{", index + 1)
	) {
		starts.push(index);
	}
	for (const start of starts.reverse()) {
		let depth = 0;
		let inString = false;
		let escaped = false;
		for (let index = start; index < text.length; index += 1) {
			const char = text[index];
			if (inString) {
				if (escaped) {
					escaped = false;
				} else if (char === "\\") {
					escaped = true;
				} else if (char === '"') {
					inString = false;
				}
				continue;
			}
			if (char === '"') {
				inString = true;
			} else if (char === "{") {
				depth += 1;
			} else if (char === "}") {
				depth -= 1;
				if (depth === 0) {
					try {
						const parsed = JSON.parse(text.slice(start, index + 1));
						if (
							parsed &&
							typeof parsed === "object" &&
							parsed.stats &&
							Array.isArray(parsed.passes)
						) {
							return parsed;
						}
					} catch {
						// Try an earlier `{`; Electron or Mocha may have logged before the report.
					}
					break;
				}
			}
		}
	}
	return null;
}

export function readReceipt(paths) {
	if (!fs.existsSync(paths.receiptPath)) {
		return null;
	}
	try {
		return readJson(paths.receiptPath);
	} catch (error) {
		throw new OracleError(
			`cannot read ${paths.receiptPath}: ${error.message}`,
		);
	}
}

export function runOracle({
	repoRoot = DEFAULT_REPO_ROOT,
	manifest,
	runlist,
	grep,
	timeout,
	env = process.env,
} = {}) {
	const paths = oraclePaths(repoRoot);
	const receipt = readReceipt(paths);
	if (!receipt) {
		throw new OracleError(
			`oracle root is not staged at ${paths.rootDir}; run stage first`,
		);
	}
	const upstream = readUpstreamState(paths.upstreamDir);
	if (!upstream.ok) {
		throw new OracleError(
			`upstream pin validation failed:\n - ${upstream.errors.join("\n - ")}`,
		);
	}
	if (receipt.upstreamCommit !== upstream.commit) {
		throw new OracleError(
			`oracle stage is stale: staged from ${String(receipt.upstreamCommit).slice(0, 12)}, upstream is ${upstream.commit.slice(0, 12)}; rerun stage`,
		);
	}
	const install = inspectInstall(paths);
	if (!install.ok) {
		throw new OracleError(
			`oracle install is not ready:\n - ${install.errors.join("\n - ")}`,
		);
	}
	if (
		!fs.existsSync(
			path.join(paths.rootDir, "test", "unit", "electron", "index.js"),
		)
	) {
		throw new OracleError(
			`staged runner missing at ${paths.rootDir}; rerun stage`,
		);
	}
	if (!fs.existsSync(path.join(paths.rootDir, "node_modules"))) {
		throw new OracleError(
			`staged root has no node_modules link at ${path.join(paths.rootDir, "node_modules")}; rerun stage`,
		);
	}
	const land = inspectLandOut(receipt.landOut);
	if (!land.ok) {
		throw new OracleError(
			`Land out recorded in the oracle receipt is not runnable:\n - ${land.errors.join("\n - ")}`,
		);
	}
	let expectedModules;
	let runListPath;
	if (manifest) {
		const parsed = readManifestFile(manifest);
		const built = buildRunList(parsed);
		fs.mkdirSync(paths.runDir, { recursive: true });
		fs.writeFileSync(paths.runListPath, built.text);
		expectedModules = built.modules;
		runListPath = paths.runListPath;
	} else if (runlist) {
		runListPath = path.resolve(runlist);
		if (!fs.existsSync(runListPath)) {
			throw new OracleError(`runlist not found: ${runListPath}`);
		}
		const lines = fs
			.readFileSync(runListPath, "utf8")
			.split(/\r?\n/)
			.map((line) => line.trim())
			.filter(Boolean);
		expectedModules = lines.map((line) => normalizeModuleId(line));
	} else {
		runListPath = paths.runListPath;
		if (!fs.existsSync(runListPath)) {
			throw new OracleError(
				`no runlist at ${runListPath}; run stage or pass --manifest/--runlist`,
			);
		}
		expectedModules = Array.isArray(receipt.modules)
			? receipt.modules.map((id) => normalizeModuleId(id))
			: [];
	}
	if (!Array.isArray(expectedModules) || expectedModules.length === 0) {
		throw new OracleError("runlist has no test modules");
	}
	const missing = expectedModules.filter(
		(moduleId) => !fs.existsSync(path.join(land.outDir, `${moduleId}.js`)),
	);
	if (missing.length > 0) {
		throw new OracleError(
			`Land out is missing compiled test module(s) selected for the oracle run: ${missing.slice(0, 5).join(", ")}${missing.length > 5 ? ", …" : ""}`,
		);
	}
	fs.mkdirSync(paths.reportsDir, { recursive: true });
	const args = [
		path.join(paths.rootDir, "test", "unit", "electron", "index.js"),
		"--workers",
		"1",
		"--reporter",
		"json",
		"--runList",
		runListPath,
	];
	if (grep) {
		args.push("--grep", String(grep));
	}
	if (timeout !== undefined && timeout !== null && timeout !== "") {
		args.push("--timeout", String(timeout));
	}
	const childEnv = { ...env };
	delete childEnv.ELECTRON_RUN_AS_NODE;
	const startedAt = new Date().toISOString();
	const outFd = fs.openSync(paths.oracleReportPath, "w");
	const errFd = fs.openSync(paths.stderrPath, "w");
	let child;
	try {
		child = spawnSync(install.binaryPath, args, {
			cwd: paths.rootDir,
			env: childEnv,
			maxBuffer: 256 * 1024 * 1024,
			stdio: ["ignore", outFd, errFd],
			windowsHide: true,
		});
	} finally {
		fs.closeSync(outFd);
		fs.closeSync(errFd);
	}
	const finishedAt = new Date().toISOString();
	const stdout = fs.readFileSync(paths.oracleReportPath, "utf8");
	const stderr = fs.readFileSync(paths.stderrPath, "utf8");
	const raw = extractMochaJson(stdout);
	if (!raw) {
		const failure = {
			args,
			error:
				child?.error?.message ??
				`oracle produced no Mocha JSON (exit ${child?.status ?? "null"}${child?.signal ? `, signal ${child.signal}` : ""})`,
			finishedAt,
			runnerExitCode: child?.status ?? null,
			runnerSignal: child?.signal ?? null,
			schema: RUN_SCHEMA,
			startedAt,
			stderrPath: paths.stderrPath,
			stderrTail: short(stderr.slice(-2000)),
			stdoutTail: short(stdout.slice(-2000)),
		};
		writeJson(paths.runMetaPath, failure);
		throw new OracleError(
			`oracle produced no Mocha JSON (exit ${child?.status ?? "null"}); see ${paths.stderrPath}\n${failure.stderrTail}`,
		);
	}
	const normalized = normalizeOracleReport(raw, {
		landOut: land.outDir,
		manifestModules: expectedModules,
		oracleRoot: paths.rootDir,
	});
	writeJson(paths.normalizedReportPath, normalized);
	const meta = {
		args,
		binary: install.binaryPath,
		finishedAt,
		landOut: land.outDir,
		normalizedReportPath: paths.normalizedReportPath,
		oracleReportPath: paths.oracleReportPath,
		runListPath,
		runnerExitCode: child?.status ?? null,
		runnerSignal: child?.signal ?? null,
		schema: RUN_SCHEMA,
		startedAt,
		stats: raw.stats ?? null,
		stderrPath: paths.stderrPath,
	};
	writeJson(paths.runMetaPath, meta);
	return { exitCode: child?.status ?? 1, meta, normalized };
}

// ---------------------------------------------------------------------------
// report loading and CLI
// ---------------------------------------------------------------------------

export function loadOracleReport(
	file,
	{ landOut, oracleRoot, manifestModules = [] } = {},
) {
	const raw = readJson(file);
	if (raw?.schema === REPORT_SCHEMA) {
		return raw;
	}
	if (
		raw &&
		typeof raw === "object" &&
		raw.stats &&
		(Array.isArray(raw.passes) || Array.isArray(raw.failures))
	) {
		return normalizeOracleReport(raw, {
			landOut,
			manifestModules,
			oracleRoot,
		});
	}
	throw new OracleError(
		`${file}: not a normalized oracle report or Mocha JSON report`,
	);
}

export function loadLandReport(file) {
	const text = fs.readFileSync(file, "utf8").trim();
	if (!text) {
		throw new OracleError(`${file}: empty Land report`);
	}
	let parsed;
	try {
		parsed = JSON.parse(text);
	} catch {
		parsed = [];
		for (const line of text.split(/\r?\n/)) {
			const trimmed = line.trim();
			if (!trimmed) {
				continue;
			}
			try {
				parsed.push(JSON.parse(trimmed));
			} catch (error) {
				throw new OracleError(
					`${file}: invalid JSON/NDJSON: ${error.message}`,
				);
			}
		}
	}
	return normalizeLandReports(parsed);
}

function printSummary(diff) {
	console.log(
		`Electron oracle diff (${diff.modules.length} modules, ${diff.cases.length} failing case(s))`,
	);
	for (const category of DIFF_CATEGORIES) {
		if (diff.categories[category] > 0) {
			console.log(`  ${category}: ${diff.categories[category]}`);
		}
	}
	for (const entry of diff.modules) {
		if (entry.category !== "agree-pass") {
			console.log(
				`  [${entry.category}] ${entry.module}: ${entry.reason}`,
			);
		}
	}
}

function usage() {
	return [
		"Usage (requires LAND_ELECTRON_ORACLE=1):",
		"  node Script/Test/ElectronOracle.mjs check   --land-out <out> [--json]",
		"  node Script/Test/ElectronOracle.mjs install [--dry-run] [--offline]",
		"  node Script/Test/ElectronOracle.mjs stage   --land-out <out> [--copy-out]",
		"  node Script/Test/ElectronOracle.mjs run     [--manifest <manifest.json> | --runlist <file>] [--grep <text>] [--timeout <ms>]",
		"  node Script/Test/ElectronOracle.mjs diff    --oracle <oracle.json> --land <land.json|ndjson> [--manifest <manifest.json>] [--land-out <out>] [--out <diff.json>] [--json]",
		"",
		"Everything writes only under <repo>/Target/ElectronOracle/; upstream is read via git show.",
	].join("\n");
}

function parseCli(argv) {
	const [command, ...rest] = argv;
	const options = {};
	const booleans = new Set([
		"json",
		"copy-out",
		"dry-run",
		"offline",
		"help",
	]);
	for (let index = 0; index < rest.length; index += 1) {
		const token = rest[index];
		if (!token.startsWith("--")) {
			throw new OracleError(
				`unexpected argument ${JSON.stringify(token)}`,
			);
		}
		const key = token.slice(2);
		if (booleans.has(key)) {
			options[key] = true;
		} else {
			const value = rest[index + 1];
			if (value === undefined || value.startsWith("--")) {
				throw new OracleError(`option --${key} needs a value`);
			}
			options[key] = value;
			index += 1;
		}
	}
	return { command, options };
}

function main(argv) {
	if (!isOracleEnabled(process.env)) {
		console.error(
			`Refusing to run the Electron oracle: ${GATE_VARIABLE} is not truthy. Set ${GATE_VARIABLE}=1 explicitly; normal product/test builds must leave it unset.`,
		);
		return 2;
	}
	if (argv[0] === "--help" || argv[0] === "-h") {
		console.log(usage());
		return 0;
	}
	let parsed;
	try {
		parsed = parseCli(argv);
	} catch (error) {
		console.error(`ElectronOracle: ${error.message}\n${usage()}`);
		return 2;
	}
	const { command, options } = parsed;
	if (options.help || command === "help" || command === undefined) {
		console.log(usage());
		return options.help || command === "help" ? 0 : 2;
	}
	try {
		if (command === "check") {
			const result = checkPrerequisites({ landOut: options["land-out"] });
			if (options.json) {
				console.log(JSON.stringify(result, null, 2));
			} else {
				console.log(
					`Electron oracle check: ${result.ok ? "READY" : "NOT READY"}`,
				);
				for (const issue of result.issues) {
					console.log(`  [missing] ${issue.code}: ${issue.message}`);
				}
				for (const warning of result.warnings) {
					console.log(
						`  [warning] ${warning.code}: ${warning.message}`,
					);
				}
				const info = result.info;
				console.log(
					`  upstream ${info.upstream.commit ? info.upstream.commit.slice(0, 12) : "absent"}; runner files ${info.upstream.runnerFiles}; fixtures ${info.upstream.fixtures}`,
				);
				console.log(
					`  install ${info.install.ok ? "ready" : "not ready"}; Land out ${info.land.outDir ?? "absent"}; modules ${info.land.modules}`,
				);
				console.log(
					`  staged ${info.staged ? `${info.staged.modules} module(s), out ${info.staged.outMode}` : "no"}`,
				);
			}
			return result.ok ? 0 : 1;
		}
		if (command === "install") {
			const result = installOracle({
				dryRun: Boolean(options["dry-run"]),
				offline: Boolean(options.offline),
			});
			if (result.dryRun) {
				console.log(JSON.stringify(result, null, 2));
			} else {
				console.log(
					`Electron oracle installed at ${result.installDir}; binary ${result.binaryPath}`,
				);
			}
			return 0;
		}
		if (command === "stage") {
			const receipt = stageOracleRoot({
				copyOut: Boolean(options["copy-out"]),
				landOut: options["land-out"],
			});
			console.log(
				`Electron oracle staged at ${oraclePaths().rootDir}: ${receipt.modules.length} module(s), out ${receipt.outMode}, upstream ${receipt.upstreamCommit.slice(0, 12)}`,
			);
			for (const warning of receipt.warnings) {
				console.log(`  warning: ${warning}`);
			}
			return 0;
		}
		if (command === "run") {
			const result = runOracle({
				grep: options.grep,
				manifest: options.manifest,
				runlist: options.runlist,
				timeout: options.timeout,
			});
			const diff = result.normalized;
			const failures = Object.values(diff.modules).reduce(
				(sum, record) => sum + record.failed,
				0,
			);
			console.log(
				`Electron oracle run: exit ${result.exitCode}; ${Object.keys(diff.modules).length} module(s), ${failures} failure(s); normalized report ${result.meta.normalizedReportPath}`,
			);
			return result.exitCode === 0 ? 0 : 1;
		}
		if (command === "diff") {
			if (!options.oracle || !options.land) {
				throw new OracleError(
					"diff requires --oracle <oracle.json> and --land <land-report.json|ndjson>",
				);
			}
			const manifestModules = options.manifest
				? readManifestFile(options.manifest).modules.map(
						(entry) => entry.module,
					)
				: [];
			const oracle = loadOracleReport(options.oracle, {
				landOut: options["land-out"],
				manifestModules,
			});
			const land = loadLandReport(options.land);
			const result = diffReports(oracle, land, { manifestModules });
			if (options.out) {
				writeJson(options.out, result);
			}
			if (options.json) {
				console.log(JSON.stringify(result, null, 2));
			} else {
				printSummary(result);
			}
			return 0;
		}
		console.error(
			`ElectronOracle: unknown subcommand ${JSON.stringify(command)}\n${usage()}`,
		);
		return 2;
	} catch (error) {
		console.error(`ElectronOracle: ${error.message}`);
		return 1;
	}
}

function isMainModule() {
	try {
		return (
			fs.realpathSync(process.argv[1]) ===
			fs.realpathSync(fileURLToPath(import.meta.url))
		);
	} catch {
		return false;
	}
}

if (isMainModule()) {
	process.exitCode = main(process.argv.slice(2));
}

export { DEFAULT_REPO_ROOT };
