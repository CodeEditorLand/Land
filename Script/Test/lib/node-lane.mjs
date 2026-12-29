/**
 * # Script/Test/lib/node-lane.mjs: run staged upstream Node tests with real Mocha
 *
 * ## Contract
 *
 * - `runNodeLane(options) -> Promise<{ exitCode, report }>`: selects manifest
 *   modules for the Node lane, refuses Node < the upstream required major,
 *   installs the upstream Node runner globals, then loads and runs each
 *   compiled module in its OWN Mocha instance with Mocha's TDD interface
 *   events, and returns a `land.test.report.v1` report.
 * - `checkNodeVersion(version, requiredMajor)`: pure runtime gate.
 * - `requiredNodeMajor(repoRoot)`: reads the upstream `remote/package.json`
 *   `nativeBuild.target` (24 today), falling back to 24.
 * - `selectModules(manifest, filters)`: module selection by manifest id.
 * - `prepareFixtureRoot({ repoRoot, outRoot, outDir })`: builds a throwaway
 *   upstream-shaped repo root (`out/` link to the staged tree, `node_modules/`
 *   link, `src/vs/` read-only test assets with an overlay for snapshot
 *   writes) so `_VSCODE_FILE_ROOT` points at a stable source/out layout.
 * - `resolveSidecarNode(repoRoot)` / `resolveNodeRuntime(repoRoot)`: newest
 *   provisioned SideCar Node runtime (`Element/SideCar/<triple>/NODE/<major>`,
 *   highest numeric major, `node.exe` on Windows or `bin/node` on POSIX);
 *   explicit `LAND_TEST_NODE` wins, `LAND_TEST_NO_SIDECAR=1` keeps the
 *   current process. `run.mjs` re-executes under that runtime once.
 * - `runNodeLane({ ..., applicability, applicabilityProfilePath, shardIndex,
 *   shardCount })`: after the run, the declarative
 *   `land.test.applicability.v1` overlay classifies only named failed tests as
 *   `not_applicable` (preserving passes and every other failure), recomputes
 *   totals and records `report.applicability` provenance. A malformed profile
 *   degrades to a warning and masks nothing. With `shardCount > 1`, only
 *   `runnable[index % count]` modules are executed in this process;
 *   host-inapplicable entries are carried by every shard and collapsed by
 *   `mergeShardReports`.
 *
 * ## Globals installed (upstream `test/unit/node/index.ts` compatible)
 *
 * `_VSCODE_FILE_ROOT`, `_VSCODE_PRODUCT_JSON`, `_VSCODE_PACKAGE_JSON`,
 * `_VSCODE_NLS_MESSAGES` (when the out root has `nls.messages.json`),
 * `__readFileInTests`, `__writeFileInTests`, `__readDirInTests`,
 * `__unlinkInTests`, `__mkdirPInTests`.
 *
 * ## Isolation and attribution
 *
 * Upstream loads every module into one Mocha instance. Mocha's TDD interface
 * keeps a per-instance suite stack and does not pop it when a `suite()`
 * callback throws, so one module that fails during registration (for example
 * a fixture read from the missing `src` tree) leaks its suite as the parent
 * of every later suite. Inherited hooks from the broken suite can then fail
 * and Mocha aborts the whole leaked subtree, leaving later modules reported
 * `empty`. Each module therefore gets a fresh Mocha instance: the suite stack,
 * hook tree and run events are private to that module. A module that throws
 * during registration is recorded as a load error and its partial suite is
 * never run.
 *
 * `test.file` is the upstream module id (`vs/.../foo.test`, no `.js`), not an
 * absolute path: upstream's snapshot helper splits `test.file` into path
 * segments under `<file root>/../src`, which only works for module ids.
 *
 * ## Fixture root (read-only staging, writable scratch)
 *
 * `_VSCODE_FILE_ROOT` is a temporary repo-shaped root whose `out/` links to
 * the staged out tree, whose `node_modules/` links to the staged dependencies,
 * and whose `src/vs/` exposes the upstream test assets (snapshots, diffing
 * fixtures, test resources) copied into a cache and linked read-only. Snapshot
 * file operations (`__*InTests`) under that `src/` tree are redirected to a
 * per-run overlay with whiteouts, so `.actual` files, new snapshots and old
 * snapshot deletions never mutate the staging tree or the upstream source.
 * The diffing fixture directory is copied per run because its test writes it
 * through `node:fs` directly.
 *
 * ## Exit codes
 *
 * 0 = ok; 1 = test/run failure (failing tests, missing module, load error,
 * unexpected zero tests, Node too old); 2 = usage/manifest error; 3 = lane
 * host adapter not wired (stubs only).
 *
 * ## Zero-test modules and cancellation noise
 *
 * Upstream runs every module in one Mocha instance and only fails on failing
 * tests/hooks, so a module that registers no tests is benign there. The Node
 * lane still fails an unlisted zero-test module as `empty` (to catch staging
 * and compilation gaps), but the documented benign perf/env/helper-only
 * modules in `BENIGN_EMPTY_MODULES` are reported `not_applicable` with their
 * reason and never count as failures. Load errors and failing hooks in those
 * modules still fail.
 *
 * Top-level `unhandledRejection` events are collected and deduplicated. A
 * rejection with the product cancellation shape (`Canceled` message, and a
 * cancellation/default error name or a bare `"Canceled"` string) is benign
 * noise from cancelled async work: it is counted in one warning and never
 * fails the run. Any other unhandled rejection stays a failing top-level
 * error, deduplicated to one entry per distinct message.
 *
 * ## Limits / deliberate deviations from upstream
 *
 * - Upstream's `Loader` and `Errors` synthetic suites are represented as
 *   top-level `errors` entries instead of extra passing tests, so totals count
 *   only real upstream tests. The product `vs/base/common/errors.js`
 *   unexpected-error handler is installed when present.
 * - Load errors are recorded per module and remaining modules still load, so
 *   one broken module does not hide the rest of the report; the run still
 *   fails.
 * - Parallel workers / reruns / coverage from upstream are out of scope here.
 * - Tests that read repo-root `src` relative to their own `import.meta.url`
 *   (e.g. `vs/code/test/node/webURLCallback.test`) still resolve against the
 *   real staged module location; staging must provide that sibling `src` tree.
 */

import fs from "node:fs";
import { createRequire } from "node:module";
import * as nodeModule from "node:module";
import os from "node:os";
import path from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

import {
	APPLICABILITY_SCHEMA,
	applicabilityProfileDigest,
	applicabilityProfilePath,
	applyApplicability,
	loadApplicabilityProfile,
	mergeTotalsPatch,
} from "./applicability.mjs";
import { benignEmptyReason, nodeEligibility } from "./eligibility.mjs";
import {
	deriveLayer,
	loadManifest,
	ManifestError,
	moduleFilePath,
	normalizeModuleID,
	packageIdentityFor,
	resolveOut,
} from "./manifest.mjs";
import {
	createReport,
	describeError,
	finalizeReport,
	makeModuleResult,
} from "./report.mjs";

export const NODE_LANE = "node";

/**
 * Whether an `unhandledRejection` reason is the product's benign cancellation
 * pattern. Matches the canonical `CancellationError` shape (`name` is
 * `Canceled`/`CancellationError` and `message` is exactly `Canceled`), a bare
 * `Error("Canceled")`, and the bare string `"Canceled"`. Real rejections
 * (other messages, other error names) stay failing.
 *
 * @param {unknown} reason
 * @returns {boolean}
 */
export function isBenignCancellation(reason) {
	if (typeof reason === "string") {
		return reason === "Canceled";
	}

	if (!reason || typeof reason !== "object") {
		return false;
	}

	const candidate = /** @type {{ message?: unknown, name?: unknown }} */ (
		reason
	);

	if (candidate.message !== "Canceled") {
		return false;
	}

	const name = typeof candidate.name === "string" ? candidate.name : "";

	return (
		name === "" ||
		name === "Canceled" ||
		name === "CancellationError" ||
		name === "Error"
	);
}

/** Fallback required major if the upstream `remote/package.json` is absent. */
export const DEFAULT_REQUIRED_NODE_MAJOR = 24;

/**
 * The major Node version upstream requires for its Node unit runner, read from
 * `remote/package.json` `nativeBuild.target` (24.23.0 today).
 *
 * @param {string} repoRoot
 * @returns {number}
 */
export function requiredNodeMajor(repoRoot) {
	const candidates = [
		path.join(
			repoRoot,
			"Dependency",
			"Microsoft",
			"Dependency",
			"Editor",
			"remote",
			"package.json",
		),
	];

	for (const candidate of candidates) {
		try {
			const parsed = JSON.parse(fs.readFileSync(candidate, "utf8"));
			const match = /^v?(\d+)\./.exec(
				String(parsed?.nativeBuild?.target ?? ""),
			);

			if (match) {
				return Number(match[1]);
			}
		} catch {
			// fall through to the constant
		}
	}

	return DEFAULT_REQUIRED_NODE_MAJOR;
}

/**
 * Pure Node runtime gate. Upstream Node unit tests require Node >= 24; the
 * runner reports the version and refuses older Node rather than bypassing the
 * check.
 *
 * @param {string} [version]
 * @param {number} [requiredMajor]
 * @returns {{ ok: boolean, major: number | null, message: string | null }}
 */
export function checkNodeVersion(
	version = process.version,
	requiredMajor = DEFAULT_REQUIRED_NODE_MAJOR,
) {
	const major = Number(/^v?(\d+)\./.exec(String(version))?.[1]);

	if (!Number.isFinite(major)) {
		return {
			major: null,
			message: `cannot determine the Node.js major version from ${JSON.stringify(version)}; the node lane requires Node >= ${requiredMajor}`,
			ok: false,
		};
	}

	if (major < requiredMajor) {
		return {
			major,
			message: `node.js unit tests require a major node.js version of ${requiredMajor} (your version is: ${major}); refusing to bypass the upstream runtime check`,
			ok: false,
		};
	}

	return { major, message: null, ok: true };
}

/**
 * The SideCar target triple for a platform/arch pair, matching
 * `Build::Contract::Target::Detect::Fn` in Maintain.
 *
 * @param {string} [platform]
 * @param {string} [arch]
 * @returns {string | null}
 */
export function sidecarTriple(
	platform = process.platform,
	arch = process.arch,
) {
	switch (`${platform}-${arch}`) {
		case "win32-x64":
			return "x86_64-pc-windows-msvc";
		case "linux-x64":
			return "x86_64-unknown-linux-gnu";
		case "linux-arm64":
			return "aarch64-unknown-linux-gnu";
		case "darwin-x64":
			return "x86_64-apple-darwin";
		case "darwin-arm64":
			return "aarch64-apple-darwin";
		default:
			return null;
	}
}

/**
 * The provisioned Node executable for one SideCar major, or `null`.
 * Windows keeps `node.exe` at the version root; POSIX keeps `bin/node`.
 *
 * @param {string} nodeRoot `<repo>/Element/SideCar/<triple>/NODE`
 * @param {number} major
 * @param {string} platform
 * @returns {string | null}
 */
function sidecarNodeExecutable(nodeRoot, major, platform) {
	const candidates =
		platform === "win32"
			? [
					path.join(nodeRoot, String(major), "node.exe"),
					path.join(nodeRoot, String(major), "bin", "node.exe"),
				]
			: [
					path.join(nodeRoot, String(major), "bin", "node"),
					path.join(nodeRoot, String(major), "node"),
				];

	for (const candidate of candidates) {
		try {
			if (fs.statSync(candidate).isFile()) {
				return candidate;
			}
		} catch {
			// try the next layout
		}
	}

	return null;
}

/**
 * Numeric SideCar Node majors that have an executable provisioned, ascending.
 * Empty/missing directories and non-numeric names are ignored.
 *
 * @param {string} repoRoot
 * @param {{ platform?: string, arch?: string, triple?: string }} [options]
 * @returns {number[]}
 */
export function installedSidecarNodeMajors(repoRoot, options = {}) {
	const platform = options.platform ?? process.platform;
	const triple =
		options.triple ?? sidecarTriple(platform, options.arch ?? process.arch);

	if (!triple) {
		return [];
	}

	const nodeRoot = path.join(repoRoot, "Element", "SideCar", triple, "NODE");
	/** @type {string[]} */
	let names;

	try {
		names = fs.readdirSync(nodeRoot);
	} catch {
		return [];
	}

	return names
		.filter((name) => /^\d+$/.test(name))
		.map((name) => Number(name))
		.filter(
			(major) =>
				sidecarNodeExecutable(nodeRoot, major, platform) !== null,
		)
		.sort((left, right) => left - right);
}

/**
 * Resolve the newest provisioned SideCar Node runtime (highest numeric major,
 * not lexical order), with the `Cache.json` version label when present.
 *
 * @param {string} repoRoot
 * @param {{ platform?: string, arch?: string, triple?: string }} [options]
 * @returns {{ triple: string, major: number, version: string | null, executable: string } | null}
 */
export function resolveSidecarNode(repoRoot, options = {}) {
	const platform = options.platform ?? process.platform;
	const triple =
		options.triple ?? sidecarTriple(platform, options.arch ?? process.arch);

	if (!triple) {
		return null;
	}

	const majors = installedSidecarNodeMajors(repoRoot, {
		...options,
		platform,
		triple,
	});

	if (majors.length === 0) {
		return null;
	}

	const major = majors[majors.length - 1];
	const nodeRoot = path.join(repoRoot, "Element", "SideCar", triple, "NODE");
	const executable = sidecarNodeExecutable(nodeRoot, major, platform);

	if (!executable) {
		return null;
	}

	/** @type {string | null} */
	let version = null;

	try {
		const cache = JSON.parse(
			fs.readFileSync(
				path.join(repoRoot, "Element", "SideCar", "Cache.json"),
				"utf8",
			),
		);
		const label = cache?.Entries?.[`${triple}/NODE/${major}`];

		if (typeof label === "string" && label.length > 0) {
			version = label;
		}
	} catch {
		// Cache.json is optional metadata; the executable is the authority.
	}

	return { executable, major, triple, version };
}

/**
 * Resolve which Node executable the CLI should use for the Node lane:
 * explicit `executable` option / `LAND_TEST_NODE` wins, then the newest
 * provisioned SideCar runtime, then the current process. `LAND_TEST_NO_SIDECAR=1`
 * disables the SideCar preference. Pure with respect to its `env` option.
 *
 * @param {string} repoRoot
 * @param {{ executable?: string, env?: Record<string, string | undefined>, platform?: string, arch?: string, triple?: string }} [options]
 * @returns {{ source: "explicit" | "sidecar" | "process", executable: string, version: string | null, major: number | null, triple?: string, exists: boolean }}
 */
export function resolveNodeRuntime(repoRoot, options = {}) {
	const env = options.env ?? process.env;
	const explicit =
		typeof options.executable === "string" &&
		options.executable.trim().length > 0
			? options.executable.trim()
			: typeof env.LAND_TEST_NODE === "string" &&
				  env.LAND_TEST_NODE.trim().length > 0
				? env.LAND_TEST_NODE.trim()
				: null;

	if (explicit) {
		const executable = path.resolve(repoRoot, explicit);
		let exists = false;

		try {
			exists = fs.statSync(executable).isFile();
		} catch {
			exists = false;
		}

		return {
			executable,
			exists,
			major:
				Number(/^v?(\d+)/.exec(path.basename(executable))?.[1]) || null,
			source: "explicit",
			version: null,
		};
	}

	if (env.LAND_TEST_NO_SIDECAR !== "1") {
		const sidecar = resolveSidecarNode(repoRoot, options);

		if (sidecar) {
			return {
				executable: sidecar.executable,
				exists: true,
				major: sidecar.major,
				source: "sidecar",
				triple: sidecar.triple,
				version: sidecar.version,
			};
		}
	}

	return {
		executable: process.execPath,
		exists: true,
		major: Number(/^v?(\d+)/.exec(process.version)?.[1]) || null,
		source: "process",
		version: process.version,
	};
}

/**
 * @param {string} value
 * @returns {string}
 */
function toPosix(value) {
	return value.replace(/\\/g, "/");
}

/**
 * @param {string} file
 * @returns {any}
 */
function readJSON(file) {
	try {
		return JSON.parse(fs.readFileSync(file, "utf8"));
	} catch {
		return undefined;
	}
}

/**
 * Link a directory to an existing directory (junction on Windows, directory
 * symlink elsewhere), falling back to a copy when links are unavailable.
 *
 * @param {string} target
 * @param {string} linkPath
 */
function linkDirectory(target, linkPath) {
	const absoluteTarget = path.resolve(target);

	fs.mkdirSync(path.dirname(linkPath), { recursive: true });

	try {
		fs.symlinkSync(
			absoluteTarget,
			linkPath,
			process.platform === "win32" ? "junction" : "dir",
		);
	} catch (error) {
		if (/** @type {any} */ (error)?.code === "EEXIST") {
			return;
		}

		fs.cpSync(absoluteTarget, linkPath, { recursive: true });
	}
}

/** Path segments under `src/vs` that a test writes directly through `node:fs`. */
const MUTABLE_FIXTURE_SEGMENTS = [
	"editor",
	"test",
	"node",
	"diffing",
	"fixtures",
];

/**
 * Create `<runSrc>/vs` from a read-only upstream `vs` tree: every directory
 * is linked (so source files, snapshots, extension resources and fixtures are
 * visible) except the diffing fixture directory, which is copied so direct
 * `node:fs` writes stay in this run's scratch root. Writes through the
 * `__*InTests` globals are redirected to the overlay by `installNodeGlobals`.
 *
 * @param {string} templateVsDir
 * @param {string} runSrcDir
 */
function linkSourceTree(templateVsDir, runSrcDir) {
	const runVsDir = path.join(runSrcDir, "vs");

	if (!fs.existsSync(templateVsDir)) {
		fs.mkdirSync(runVsDir, { recursive: true });
		return;
	}

	/**
	 * @param {string} templateDir
	 * @param {string} runDir
	 * @param {number} depth
	 */
	const linkLevel = (templateDir, runDir, depth) => {
		if (depth === MUTABLE_FIXTURE_SEGMENTS.length) {
			fs.cpSync(templateDir, runDir, { recursive: true });
			return;
		}

		fs.mkdirSync(runDir, { recursive: true });

		for (const entry of fs.readdirSync(templateDir, {
			withFileTypes: true,
		})) {
			const from = path.join(templateDir, entry.name);
			const to = path.join(runDir, entry.name);

			if (
				entry.isDirectory() &&
				entry.name === MUTABLE_FIXTURE_SEGMENTS[depth]
			) {
				linkLevel(from, to, depth + 1);
			} else if (entry.isDirectory()) {
				linkDirectory(from, to);
			} else if (entry.isFile()) {
				fs.copyFileSync(from, to);
			}
		}
	};

	linkLevel(templateVsDir, runVsDir, 0);
}

/**
 * Whether the compiled tree looks like the staged upstream VS Code tree (as
 * opposed to a tiny self-test fixture), so upstream test assets are mounted.
 *
 * @param {string} outDir
 */
function looksLikeUpstreamOut(outDir) {
	return [
		"base/test/common/snapshot.js",
		"editor/test/node/diffing/fixtures.test.js",
		"platform/telemetry/test/common/telemetryUtils.test.js",
	].some((relative) =>
		fs.existsSync(path.join(outDir, ...relative.split("/"))),
	);
}

/**
 * The staged package root (`<Target>`) that owns `out/`, `node_modules/`,
 * `test-runtime.json`, `src/` and `test-runtime/node_modules/`. For the tiny
 * self-test fixtures `outRoot` is already the fixture root; for upstream-shaped
 * trees `outRoot` is `<Target>/out`.
 *
 * @param {string} outRoot
 * @returns {string}
 */
function stagedRootFor(outRoot) {
	return path.basename(outRoot).toLowerCase() === "out"
		? path.dirname(outRoot)
		: outRoot;
}

/**
 * Run `fn` with `process.cwd()` temporarily set to `directory`, always
 * restoring the previous working directory in `finally` (including when the
 * module throws during load, a test fails, or the watchdog aborts).
 * Upstream Node tests run from the repository root and use
 * `join(process.cwd(), 'src')` / `'build'` as grant roots; the fixture root is
 * the prepared repo-shaped root that exposes `src/`, `build/`, `resources/`
 * and `out/`.
 *
 * @template T
 * @param {string | null | undefined} directory
 * @param {() => Promise<T> | T} fn
 * @returns {Promise<T>}
 */
export async function withWorkingDirectory(directory, fn) {
	if (typeof directory !== "string" || directory.length === 0) {
		return await fn();
	}

	const previous = process.cwd();
	process.chdir(directory);

	try {
		return await fn();
	} finally {
		process.chdir(previous);
	}
}

/**
 * Read the optional Rest `Test::Stage::Runtime` companion
 * `<Target>/test-runtime.json`. Returns `null` when absent or unusable so old
 * staged trees keep working unchanged.
 *
 * @param {string} stagedRoot
 * @returns {{ fixtures?: { files?: string[], root?: string }, modules?: { entries?: string[], root?: string, packages?: Array<Record<string, any>> }, schema?: number, unavailable?: Record<string, string> } | null}
 */
export function readTestRuntime(stagedRoot) {
	const parsed = readJSON(path.join(stagedRoot, "test-runtime.json"));

	if (!parsed || typeof parsed !== "object" || Array.isArray(parsed)) {
		return null;
	}

	if (
		parsed.schema !== undefined &&
		parsed.schema !== null &&
		parsed.schema !== 1
	) {
		return null;
	}

	return parsed;
}

/**
 * Replace a linked (symlink/junction) directory in the scratch tree with a
 * real directory whose entries link back to the upstream template, so an
 * overlay file can be written inside it without mutating the read-only tree.
 *
 * @param {string} runDir
 * @param {string} templateDir
 */
function materializeLinkedDirectory(runDir, templateDir) {
	let stat;

	try {
		stat = fs.lstatSync(runDir);
	} catch {
		fs.mkdirSync(runDir, { recursive: true });
		return;
	}

	if (!stat.isSymbolicLink()) {
		return;
	}

	try {
		fs.unlinkSync(runDir);
	} catch {
		fs.rmdirSync(runDir);
	}

	fs.mkdirSync(runDir, { recursive: true });

	if (!fs.existsSync(templateDir)) {
		return;
	}

	for (const entry of fs.readdirSync(templateDir, { withFileTypes: true })) {
		const from = path.join(templateDir, entry.name);
		const to = path.join(runDir, entry.name);

		if (entry.isDirectory()) {
			linkDirectory(from, to);
		} else if (entry.isFile()) {
			fs.copyFileSync(from, to);
		}
	}
}

/**
 * Overlay the curated `<Target>/src` fixture files listed in
 * `test-runtime.json` onto the fixture root's scratch `src/vs` tree. The
 * upstream source tree stays read-only: every directory on an overlay path is
 * materialised as a real scratch directory first.
 *
 * @param {string} templateVsDir
 * @param {string} runVsDir
 * @param {string} overlaySrcDir
 * @param {string[]} files
 * @returns {number} number of fixture files copied
 */
function overlayRuntimeFixtures(templateVsDir, runVsDir, overlaySrcDir, files) {
	let copied = 0;
	const templateSrcDir = path.dirname(templateVsDir);
	const runSrcDir = path.dirname(runVsDir);

	for (const rawFile of Array.isArray(files) ? files : []) {
		if (typeof rawFile !== "string" || rawFile.length === 0) {
			continue;
		}

		const segments = rawFile.replace(/\\/g, "/").split("/");

		if (
			segments.length < 2 ||
			segments[0] !== "vs" ||
			segments.some(
				(segment) =>
					segment.length === 0 ||
					segment === "." ||
					segment === ".." ||
					segment.includes(":") ||
					segment.includes("\0"),
			)
		) {
			continue;
		}

		const source = path.join(overlaySrcDir, ...segments);

		if (!fs.existsSync(source) || !fs.statSync(source).isFile()) {
			continue;
		}

		let runDir = runSrcDir;
		let templateDir = templateSrcDir;

		for (let index = 0; index < segments.length - 1; index++) {
			const segment = segments[index];

			runDir = path.join(runDir, segment);
			templateDir = path.join(templateDir, segment);

			if (!fs.existsSync(runDir)) {
				fs.mkdirSync(runDir, { recursive: true });
				continue;
			}

			materializeLinkedDirectory(runDir, templateDir);
		}

		const destination = path.join(runDir, segments[segments.length - 1]);

		fs.mkdirSync(path.dirname(destination), { recursive: true });
		fs.rmSync(destination, { force: true, recursive: true });
		fs.copyFileSync(source, destination);
		copied++;
	}

	return copied;
}

/**
 * Build `<fixture>/node_modules` as a real directory that merges the product's
 * staged packages with the test-runtime packages at package level. Scope
 * directories (`@vscode`, `@microsoft`, ...) are never replaced wholesale, so
 * a test-runtime package can join a scope that already holds product packages.
 * Test-runtime packages override same-name product packages (for example
 * `jschardet` 3.1.4 over a product-staged 4.1.0); product packages that are
 * not overridden stay available.
 *
 * @param {{ destination: string, productDir?: string | null, runtimeDir?: string | null, runtimeEntries?: string[] }} options
 * @returns {{ linked: string[], replaced: string[], skipped: string[] }}
 */
export function mergeFixtureNodeModules({
	destination,
	productDir,
	runtimeDir,
	runtimeEntries,
}) {
	const linked = [];
	const replaced = [];
	const skipped = [];
	fs.mkdirSync(destination, { recursive: true });

	/**
	 * @param {string} source
	 * @param {string} target
	 * @param {string} label
	 * @param {boolean} [override]
	 */
	const linkPackage = (source, target, label, override = false) => {
		if (!fs.existsSync(source)) {
			return;
		}

		if (fs.existsSync(target)) {
			if (!override) {
				skipped.push(label);
				return;
			}

			// The target is a package-level link/junction (never a scope
			// directory); replace only this package so the rest of the scope
			// and all other product packages remain linked.
			fs.rmSync(target, { force: true, recursive: true });
			replaced.push(label);
		}

		linkDirectory(source, target);
		if (!replaced.includes(label)) {
			linked.push(label);
		}
	};

	/** @param {string | null | undefined} sourceDir @param {boolean} [override] */
	const addDirectory = (sourceDir, override = false) => {
		if (!sourceDir || !fs.existsSync(sourceDir)) {
			return;
		}

		for (const entry of fs.readdirSync(sourceDir, {
			withFileTypes: true,
		})) {
			if (!entry.isDirectory()) {
				continue;
			}

			const from = path.join(sourceDir, entry.name);
			const to = path.join(destination, entry.name);

			if (entry.name.startsWith("@")) {
				fs.mkdirSync(to, { recursive: true });

				for (const child of fs.readdirSync(from, {
					withFileTypes: true,
				})) {
					if (!child.isDirectory()) {
						continue;
					}

					linkPackage(
						path.join(from, child.name),
						path.join(to, child.name),
						`${entry.name}/${child.name}`,
						override,
					);
				}
			} else {
				linkPackage(from, to, entry.name, override);
			}
		}
	};

	addDirectory(productDir);

	if (Array.isArray(runtimeEntries) && runtimeEntries.length > 0) {
		for (const rawName of runtimeEntries) {
			if (typeof rawName !== "string" || rawName.length === 0) {
				continue;
			}

			const segments = rawName.replace(/\\/g, "/").split("/");

			if (
				segments.some(
					(segment) =>
						segment.length === 0 ||
						segment === "." ||
						segment === ".." ||
						segment.includes(":"),
				)
			) {
				continue;
			}

			if (segments.length === 1) {
				linkPackage(
					path.join(runtimeDir ?? "", segments[0]),
					path.join(destination, segments[0]),
					segments[0],
					true,
				);
			} else if (segments.length === 2 && segments[0].startsWith("@")) {
				const scopeDir = path.join(destination, segments[0]);
				fs.mkdirSync(scopeDir, { recursive: true });
				linkPackage(
					path.join(runtimeDir ?? "", segments[0], segments[1]),
					path.join(scopeDir, segments[1]),
					`${segments[0]}/${segments[1]}`,
					true,
				);
			}
		}
	} else {
		addDirectory(runtimeDir, true);
	}

	return { linked, replaced, skipped };
}

/**
 * Install a Node `module.registerHooks` resolver fallback so bare ESM/CJS
 * imports from modules whose real path is under the staged out tree, product
 * `node_modules`, `extensions`, or fixture root can resolve packages that Rest
 * staged only under `<Target>/test-runtime/node_modules` (for example a
 * product CJS package under `node_modules/@microsoft/...` requiring
 * `@microsoft/dev-tunnels-ssh`). Normal resolution always wins; the fallback
 * only runs when it fails, for a bare specifier, from an allowed parent root.
 *
 * @param {{ outDir: string, runtimeModulesDir: string | null | undefined, parentRoots?: Array<string | null | undefined> }} options
 * @returns {{ deregister: () => void } | null}
 */
export function installTestRuntimeResolver({
	outDir,
	runtimeModulesDir,
	parentRoots = [],
}) {
	const registerHooks = nodeModule.registerHooks;

	if (
		typeof registerHooks !== "function" ||
		!runtimeModulesDir ||
		!fs.existsSync(runtimeModulesDir)
	) {
		return null;
	}

	/** @param {string} value */
	const real = (value) => {
		try {
			return fs.realpathSync.native(value);
		} catch {
			return path.resolve(value);
		}
	};
	const allowedRoots = [
		...new Set(
			[outDir, ...parentRoots]
				.filter((root) => typeof root === "string" && root.length > 0)
				.map(real),
		),
	];
	const realRuntimeDir = real(runtimeModulesDir);
	const syntheticParent = pathToFileURL(
		path.join(realRuntimeDir, "__land_test_runtime_parent__.mjs"),
	).href;
	const syntheticRequire = createRequire(syntheticParent);

	/** @param {string} specifier */
	const isBareSpecifier = (specifier) =>
		typeof specifier === "string" &&
		specifier.length > 0 &&
		!specifier.startsWith(".") &&
		!specifier.startsWith("/") &&
		!specifier.startsWith("\\") &&
		!/^[a-zA-Z][a-zA-Z0-9+.-]*:/.test(specifier);

	/** @param {unknown} parentURL */
	const parentIsAllowed = (parentURL) => {
		if (typeof parentURL !== "string" || !parentURL.startsWith("file:")) {
			return false;
		}

		try {
			const parentPath = real(
				fileURLToPath(/** @type {string} */ (parentURL)),
			);
			return allowedRoots.some(
				(root) =>
					parentPath === root ||
					parentPath.startsWith(root + path.sep),
			);
		} catch {
			return false;
		}
	};

	const handle = registerHooks({
		resolve(specifier, context, nextResolve) {
			try {
				return nextResolve(specifier, context);
			} catch (error) {
				if (
					!isBareSpecifier(specifier) ||
					!parentIsAllowed(context?.parentURL)
				) {
					throw error;
				}

				try {
					// CJS `require` keeps the original Require stack when
					// nextResolve is retried with another parentURL, so resolve
					// the package through a synthetic require parent instead and
					// hand Node the concrete file URL.
					if (
						Array.isArray(context?.conditions) &&
						context.conditions.includes("require")
					) {
						const resolvedPath =
							syntheticRequire.resolve(specifier);
						const extension = path
							.extname(resolvedPath)
							.toLowerCase();
						/** @type {Record<string, unknown>} */
						const result = {
							shortCircuit: true,
							url: pathToFileURL(resolvedPath).href,
						};

						if (extension === ".cjs") {
							result.format = "commonjs";
						} else if (extension === ".mjs") {
							result.format = "module";
						}

						return result;
					}

					return nextResolve(specifier, {
						...context,
						parentURL: syntheticParent,
					});
				} catch {
					throw error;
				}
			}
		},
	});

	return {
		deregister() {
			handle?.deregister?.();
		},
	};
}

/**
 * Remove a throwaway tree, tolerating transient Windows sharing violations.
 *
 * Git and other test child processes can briefly keep handles on files under
 * the fixture root after a module finishes (`EPERM`, `EBUSY`, `ENOTEMPTY`
 * from `fs.rmSync`). `maxRetries`/`retryDelay` make Node itself back off for
 * those codes; the outer loop adds a bounded synchronous backoff and reports
 * whether the tree is gone instead of throwing, so a completed run always
 * keeps its original test result and report.
 *
 * @param {string} target
 * @param {{ attempts?: number, delayMs?: number }} [options]
 * @returns {boolean} true when the tree is gone
 */
export function removeTreeWithRetry(
	target,
	{ attempts = 8, delayMs = 125 } = {},
) {
	/** @type {NodeJS.ErrnoException | undefined} */
	let lastError;
	const retryable = new Set([
		"EBUSY",
		"EPERM",
		"ENOTEMPTY",
		"EACCES",
		"EMFILE",
		"ENFILE",
	]);

	for (let attempt = 0; attempt < attempts; attempt++) {
		try {
			fs.rmSync(target, {
				force: true,
				maxRetries: 4,
				recursive: true,
				retryDelay: delayMs,
			});
			return true;
		} catch (error) {
			lastError = /** @type {NodeJS.ErrnoException} */ (error);

			if (!retryable.has(lastError?.code ?? "")) {
				break;
			}

			if (attempt + 1 < attempts) {
				// Synchronous short backoff: cleanup runs in a `finally` block
				// that cannot await, and the run has already produced its result.
				Atomics.wait(
					new Int32Array(new SharedArrayBuffer(4)),
					0,
					0,
					delayMs * (attempt + 1),
				);
			}
		}
	}

	if (!fs.existsSync(target)) {
		return true;
	}

	process.stderr.write(
		`land-test: warning: could not remove fixture root ${target}: ${lastError?.message ?? lastError}\n`,
	);

	return false;
}

/**
 * Build a throwaway repo-shaped fixture root for the Node lane.
 *
 * Layout (all under a fresh temp directory, removed by `cleanup()`):
 *
 * - `out` -> staged out tree (contains `vs/` and `nls.messages.json`)
 * - `node_modules` -> real directory merging staged product packages with
 *   `<Target>/test-runtime/node_modules` packages at package level (scopes are
 *   merged, never replaced)
 * - `extensions` -> staged `extensions` (when present)
 * - `build` -> upstream Editor `build` (policy data read by agentHost tests)
 * - `resources` -> staged repo-root `resources` (when present)
 * - `product.json`, `package.json` -> copies from the staged root
 * - `src/vs/...` -> read-only links to the upstream source tree; the
 *   diffing fixtures directory is copied fresh for this run, and curated
 *   `<Target>/src` fixture files from `test-runtime.json` are overlaid onto it
 * - `.build/` -> writable scratch directory (upstream tests create temporary
 *   fixtures under `join(process.cwd(), '.build', ...)`)
 * - `.overlay/` -> scratch for `__*InTests` writes under `src`
 *
 * @param {{ repoRoot: string, outRoot: string, outDir: string }} options
 */
export function prepareFixtureRoot({ repoRoot, outRoot, outDir }) {
	const root = fs.mkdtempSync(path.join(os.tmpdir(), "land-test-root-"));

	try {
		const runOutRoot = path.join(root, "out");
		linkDirectory(outRoot, runOutRoot);

		// Upstream layout is `<repo>/out/vs` with `<repo>/node_modules`,
		// `package.json` and `product.json` beside `out/`. Self-test fixtures
		// put `vs/` directly in their root, so `outRoot` is already the root.
		const stagedRoot = stagedRootFor(outRoot);
		const runtime = readTestRuntime(stagedRoot);
		const stagedNodeModules = path.join(stagedRoot, "node_modules");
		const runtimeModulesDir = runtime
			? path.resolve(
					stagedRoot,
					runtime.modules?.root ?? "test-runtime/node_modules",
				)
			: null;
		const fixtureNodeModules = path.join(root, "node_modules");

		if (
			fs.existsSync(stagedNodeModules) ||
			(runtimeModulesDir && fs.existsSync(runtimeModulesDir))
		) {
			mergeFixtureNodeModules({
				destination: fixtureNodeModules,
				productDir: stagedNodeModules,
				runtimeDir: runtimeModulesDir,
				runtimeEntries: runtime?.modules?.entries,
			});
		}

		const stagedExtensions = path.join(stagedRoot, "extensions");

		if (fs.existsSync(stagedExtensions)) {
			linkDirectory(stagedExtensions, path.join(root, "extensions"));
		}

		// WebClientServer resolves `/static/resources/server/...` against the
		// parent of FileAccess's out root (APP_ROOT = dirname(out)), so the
		// fixture root must expose the staged repo-root `resources/` directory
		// beside `out/` just like a real upstream checkout.
		const stagedResources = path.join(stagedRoot, "resources");

		if (fs.existsSync(stagedResources)) {
			linkDirectory(stagedResources, path.join(root, "resources"));
		}

		for (const name of ["product.json", "package.json"]) {
			const source = path.join(stagedRoot, name);

			if (fs.existsSync(source)) {
				fs.copyFileSync(source, path.join(root, name));
			}
		}

		const upstreamSrc = path.join(
			repoRoot,
			"Dependency",
			"Microsoft",
			"Dependency",
			"Editor",
			"src",
		);
		const upstreamBuild = path.join(
			repoRoot,
			"Dependency",
			"Microsoft",
			"Dependency",
			"Editor",
			"build",
		);

		if (fs.existsSync(upstreamBuild)) {
			linkDirectory(upstreamBuild, path.join(root, "build"));
		}

		const fixtureSrc = path.join(stagedRoot, "src");
		/** @type {string | null} */
		let sourceRoot = null;
		/** @type {string | null} */
		let templateVs = null;

		// The new Rest runtime stages only curated fixture files under
		// `<Target>/src`; those are an overlay, not a complete source tree.
		// Prefer the real upstream source as the link template whenever the
		// compiled tree looks like upstream, then overlay the staged fixtures.
		if (
			looksLikeUpstreamOut(outDir) &&
			fs.existsSync(path.join(upstreamSrc, "vs"))
		) {
			sourceRoot = upstreamSrc;
			templateVs = path.join(upstreamSrc, "vs");
		} else if (fs.existsSync(path.join(fixtureSrc, "vs"))) {
			sourceRoot = fixtureSrc;
			templateVs = path.join(fixtureSrc, "vs");
		}

		const srcDir = path.join(root, "src");

		fs.mkdirSync(srcDir, { recursive: true });

		if (templateVs) {
			linkSourceTree(templateVs, srcDir);
		}

		const overlayedFixtures = templateVs
			? overlayRuntimeFixtures(
					templateVs,
					path.join(srcDir, "vs"),
					runtime?.fixtures?.root
						? path.resolve(stagedRoot, runtime.fixtures.root)
						: fixtureSrc,
					runtime?.fixtures?.files ?? [],
				)
			: 0;

		const overlayDir = path.join(root, ".overlay");
		// Tests run with cwd at this fixture root and create temporary fixtures
		// under `join(process.cwd(), '.build', ...)`. Keep that writable scratch
		// local to the throwaway root instead of mutating the Land repository.
		fs.mkdirSync(path.join(root, ".build"), { recursive: true });
		const fileRootURL = pathToFileURL(runOutRoot).href.endsWith("/")
			? pathToFileURL(runOutRoot).href
			: `${pathToFileURL(runOutRoot).href}/`;

		return {
			cleanup() {
				// Never throw: a transient Windows lock on a leftover temp file
				// must not discard the result of an otherwise completed run.
				removeTreeWithRetry(root);
			},
			fileRootURL,
			fixtureNodeModules,
			nodeModulesDir: fixtureNodeModules,
			outDir: runOutRoot,
			overlayDir,
			overlayedFixtures,
			root,
			runtime,
			runtimeModulesDir,
			sourceRoot,
			srcDir,
		};
	} catch (error) {
		removeTreeWithRetry(root);
		throw error;
	}
}

/**
 * Map a path under the fixture root's `src` to its overlay/tombstone path.
 *
 * @param {ReturnType<typeof prepareFixtureRoot>} fixture
 * @param {string} file
 */
function overlayFor(fixture, file) {
	if (!fixture) {
		return null;
	}

	const absolute = path.resolve(file);
	const relative = path.relative(path.resolve(fixture.srcDir), absolute);

	if (!relative || relative.startsWith("..") || path.isAbsolute(relative)) {
		return null;
	}

	const segments = relative.split(path.sep);

	return {
		overlay: path.join(fixture.overlayDir, "src", ...segments),
		shared: absolute,
		tombstone: path.join(
			fixture.overlayDir,
			".deleted",
			"src",
			...segments,
		),
	};
}

/**
 * @param {string} pathValue
 * @returns {NodeJS.ErrnoException}
 */
function enoent(pathValue) {
	const error = /** @type {NodeJS.ErrnoException} */ (
		new Error(`ENOENT: no such file or directory, open '${pathValue}'`)
	);
	error.code = "ENOENT";
	return error;
}

/**
 * Resolve the upstream-compatible VS Code metadata globals for a compiled
 * `vs` directory.
 *
 * @param {string} repoRoot
 * @param {string} vsDir
 * @param {string} outRoot
 * @param {{ fixtureRoot?: boolean }} [options] when `fixtureRoot` is true,
 *   `_VSCODE_FILE_ROOT` points at a prepared upstream-shaped fixture root
 *   instead of the raw `outRoot` (used by the Node lane; other callers keep
 *   the plain out-root URL).
 */
export function resolveVSCodeGlobals(repoRoot, vsDir, outRoot, options = {}) {
	const editorRoot = path.join(
		repoRoot,
		"Dependency",
		"Microsoft",
		"Dependency",
		"Editor",
	);
	const productCandidates = [
		path.join(path.dirname(outRoot), "product.json"),
		path.join(outRoot, "product.json"),
		path.join(vsDir, "product.json"),
		path.join(editorRoot, "product.json"),
		path.join(repoRoot, "product.json"),
	];
	const packageCandidates = [
		path.join(path.dirname(outRoot), "package.json"),
		path.join(outRoot, "package.json"),
		path.join(vsDir, "package.json"),
		path.join(editorRoot, "package.json"),
		path.join(repoRoot, "package.json"),
	];

	/** @type {{ path: string, json: any } | undefined} */
	let product;
	/** @type {{ path: string, json: any } | undefined} */
	let packageJSON;

	for (const candidate of productCandidates) {
		const json = readJSON(candidate);

		if (json && typeof json === "object") {
			product = { json, path: candidate };
			break;
		}
	}

	for (const candidate of packageCandidates) {
		const json = readJSON(candidate);

		if (json && typeof json === "object") {
			packageJSON = { json, path: candidate };
			break;
		}
	}

	const nlsPath = path.join(outRoot, "nls.messages.json");
	const nlsMessages = fs.existsSync(nlsPath) ? readJSON(nlsPath) : undefined;
	const fixture =
		options.fixtureRoot === true
			? prepareFixtureRoot({ outDir: vsDir, outRoot, repoRoot })
			: null;

	return {
		cleanup: fixture ? () => fixture.cleanup() : undefined,
		fileRootURL: fixture
			? fixture.fileRootURL
			: pathToFileURL(outRoot).href,
		fixture,
		nlsMessages,
		outRoot,
		packageJSON: packageJSON?.json ?? {},
		packagePath: packageJSON?.path ?? null,
		productJSON: product?.json ?? {},
		productPath: product?.path ?? null,
	};
}

/**
 * Install the upstream Node runner globals on `globalThis`.
 *
 * @param {ReturnType<typeof resolveVSCodeGlobals>} globals
 */
export function installNodeGlobals(globals) {
	const fixture = globals.fixture ?? null;

	/** @param {string} file */
	const readFile = async (file) => {
		const info = overlayFor(fixture, file);

		if (!info) {
			return fs.promises.readFile(file, "utf-8");
		}

		if (fs.existsSync(info.tombstone)) {
			throw enoent(info.shared);
		}

		return fs.promises.readFile(
			fs.existsSync(info.overlay) ? info.overlay : info.shared,
			"utf-8",
		);
	};

	/** @param {string} file @param {string | Buffer} contents */
	const writeFile = async (file, contents) => {
		const info = overlayFor(fixture, file);

		if (!info) {
			return fs.promises.writeFile(file, contents);
		}

		await fs.promises.mkdir(path.dirname(info.overlay), {
			recursive: true,
		});
		await fs.promises.rm(info.tombstone, { force: true });
		return fs.promises.writeFile(info.overlay, contents);
	};

	/** @param {string} dir */
	const mkdirP = async (dir) => {
		const info = overlayFor(fixture, dir);
		return fs.promises.mkdir(info ? info.overlay : dir, {
			recursive: true,
		});
	};

	/** @param {string} dir */
	const readDir = async (dir) => {
		const info = overlayFor(fixture, dir);

		if (!info) {
			return fs.promises.readdir(dir);
		}

		/** @param {string} target */
		const entries = async (target) => {
			try {
				return await fs.promises.readdir(target);
			} catch (error) {
				if (/** @type {any} */ (error)?.code === "ENOENT") {
					return [];
				}

				throw error;
			}
		};
		const shared = await entries(info.shared);
		const overlay = await entries(info.overlay);
		const deleted = new Set(await entries(info.tombstone));

		return [...new Set([...shared, ...overlay])].filter(
			(name) => !deleted.has(name),
		);
	};

	/** @param {string} file */
	const unlink = async (file) => {
		const info = overlayFor(fixture, file);

		if (!info) {
			return fs.promises.unlink(file);
		}

		if (fs.existsSync(info.overlay)) {
			return fs.promises.unlink(info.overlay);
		}

		if (fs.existsSync(info.shared)) {
			// Whiteout: hide the read-only shared file for this run only.
			await fs.promises.mkdir(path.dirname(info.tombstone), {
				recursive: true,
			});
			return fs.promises.writeFile(info.tombstone, "");
		}

		return fs.promises.unlink(info.shared);
	};

	Object.assign(globalThis, {
		_VSCODE_FILE_ROOT: globals.fileRootURL,
		_VSCODE_PACKAGE_JSON: globals.packageJSON,
		_VSCODE_PRODUCT_JSON: globals.productJSON,
		__mkdirPInTests: mkdirP,
		__readDirInTests: readDir,
		__readFileInTests: readFile,
		__unlinkInTests: unlink,
		__writeFileInTests: writeFile,
	});

	if (globals.nlsMessages !== undefined) {
		Object.assign(globalThis, {
			_VSCODE_NLS_MESSAGES: globals.nlsMessages,
		});
	}
}

/**
 * @returns {Promise<any>}
 */
async function loadMocha() {
	try {
		const imported = await import("mocha");
		const Mocha = imported.default ?? imported;

		if (typeof Mocha !== "function") {
			throw new Error("mocha did not export a constructor");
		}

		return Mocha;
	} catch (error) {
		throw new Error(
			`cannot load mocha from workspace dependencies: ${error instanceof Error ? error.message : String(error)}. Run pnpm install (the root devDependencies pin the upstream Mocha 10 line).`,
		);
	}
}

/**
 * @returns {string | null}
 */
function mochaVersion() {
	try {
		const require = createRequire(import.meta.url);
		/** @type {string} */
		let entry;

		try {
			entry = require.resolve("mocha/package.json");
		} catch {
			entry = require.resolve("mocha");
		}

		let directory = path.dirname(entry);

		for (let depth = 0; depth < 6; depth++) {
			const candidate = path.join(directory, "package.json");
			const parsed = readJSON(candidate);

			if (
				parsed?.name === "mocha" &&
				typeof parsed.version === "string"
			) {
				return parsed.version;
			}

			const parent = path.dirname(directory);

			if (parent === directory) {
				break;
			}

			directory = parent;
		}

		return null;
	} catch {
		return null;
	}
}

/** A Mocha reporter that prints nothing, for machine-only runs. */
function NoopReporter() {}

/**
 * Select manifest modules by id filters.
 *
 * @param {{ modules: Array<{ module: string }> }} manifest
 * @param {string[]} filters
 * @returns {{ selectedIDs: Set<string> | null, missingRequested: string[] }}
 */
export function selectModules(manifest, filters = []) {
	if (!Array.isArray(filters) || filters.length === 0) {
		return { missingRequested: [], selectedIDs: null };
	}

	const byID = new Map(
		manifest.modules.map((record) => [record.module, record]),
	);
	/** @type {Set<string>} */
	const selectedIDs = new Set();
	/** @type {string[]} */
	const missingRequested = [];

	for (const rawFilter of filters) {
		for (const part of String(rawFilter).split(",")) {
			const requested = normalizeModuleID(part);

			if (!requested) {
				continue;
			}

			const candidates = [requested];

			if (requested.startsWith("vs/")) {
				candidates.push(requested.slice(3));
			} else {
				candidates.push(`vs/${requested}`);
			}

			const found = candidates
				.map((candidate) => byID.get(candidate))
				.find(Boolean);

			if (found) {
				selectedIDs.add(found.module);
			} else if (!missingRequested.includes(requested)) {
				missingRequested.push(requested);
			}
		}
	}

	return { missingRequested, selectedIDs };
}

/**
 * Run the Node lane.
 *
 * @param {{
 *   out: string,
 *   variant?: string | null,
 *   modules?: string[],
 *   grep?: string | null,
 *   timeout?: number,
 *   reporter?: string,
 *   includeTests?: boolean,
 *   repoRoot: string,
 *   cwd?: string,
 *   applicability?: boolean,
 *   applicabilityProfilePath?: string,
 *   applicabilityContext?: Record<string, any>,
 *   shardIndex?: number,
 *   shardCount?: number,
 *   nodeRuntime?: { source: string, executable: string, version?: string | null, major?: number | null, triple?: string },
 * }} options
 * @returns {Promise<{ exitCode: number, report: Record<string, any> }>}
 */
export async function runNodeLane(options) {
	const {
		out,
		variant = null,
		modules: moduleFilters = [],
		grep = null,
		timeout = 5000,
		reporter = "spec",
		includeTests = false,
		repoRoot,
		cwd = process.cwd(),
		applicability = true,
		applicabilityProfilePath: profilePathOption = undefined,
		applicabilityContext = {},
		shardIndex: shardIndexOption = 0,
		shardCount: shardCountOption = 1,
		nodeRuntime = undefined,
	} = options;
	const shardCount = Math.max(
		1,
		Math.trunc(Number.isFinite(shardCountOption) ? shardCountOption : 1),
	);
	const shardIndex = Math.min(
		shardCount - 1,
		Math.max(
			0,
			Math.trunc(
				Number.isFinite(shardIndexOption) ? shardIndexOption : 0,
			),
		),
	);
	const runtimeInfo = nodeRuntime ?? {
		executable: process.execPath,
		major: Number(/^v?(\d+)/.exec(process.version)?.[1]) || null,
		source:
			process.env.LAND_TEST_NODE_SOURCE === "sidecar" ||
			process.env.LAND_TEST_REEXEC === "1"
				? "sidecar"
				: "process",
		version: process.version,
	};
	const nodeVersion = process.version;
	const requiredMajor = requiredNodeMajor(repoRoot);
	const versionCheck = checkNodeVersion(nodeVersion, requiredMajor);

	/** @type {ReturnType<typeof resolveOut> | undefined} */
	let resolved;
	/** @type {ReturnType<typeof loadManifest> | undefined} */
	let manifest;

	try {
		resolved = resolveOut(out, cwd);
		manifest = loadManifest(resolved.manifestPath);
	} catch (error) {
		const message = error instanceof Error ? error.message : String(error);
		const report = createReport({
			lane: NODE_LANE,
			manifestInfo: null,
			nodeVersion,
			packageIdentity: null,
			selection: {
				grep: grep ?? null,
				modules: moduleFilters.length > 0 ? [...moduleFilters] : null,
			},
			target: resolved
				? {
						manifest: toPosix(resolved.manifestPath),
						out: toPosix(resolved.outDir),
					}
				: null,
			variant,
			warnings: [],
		});
		report.errors.push(message);
		finalizeReport(report);

		return { exitCode: error instanceof ManifestError ? 2 : 1, report };
	}

	const manifestInfo = {
		...(manifest.build && typeof manifest.build === "object"
			? { build: manifest.build }
			: {}),
		generator: manifest.generator,
		moduleCount: manifest.modules.length,
		roots: manifest.roots,
		schema: manifest.schema,
	};
	const report = createReport({
		lane: NODE_LANE,
		manifestInfo,
		nodeVersion,
		packageIdentity: packageIdentityFor(resolved.outDir, repoRoot),
		selection: {
			grep: grep ?? null,
			modules: moduleFilters.length > 0 ? [...moduleFilters] : null,
		},
		target: {
			manifest: toPosix(resolved.manifestPath),
			out: toPosix(resolved.outDir),
		},
		variant,
		warnings: [...manifest.warnings],
	});
	report.nodeRuntime = runtimeInfo;

	if (shardCount > 1) {
		report.shards = { count: shardCount, index: shardIndex };
	}

	if (!versionCheck.ok) {
		report.errors.push(versionCheck.message);
		finalizeReport(report);

		return { exitCode: 1, report };
	}

	const { selectedIDs, missingRequested } = selectModules(
		manifest,
		moduleFilters,
	);
	const orderedRecords = manifest.modules.filter(
		(record) => selectedIDs === null || selectedIDs.has(record.module),
	);
	/** @type {Map<string, ReturnType<typeof makeModuleResult>>} */
	const results = new Map();
	/** @type {Array<{ record: any, file: string }>} */
	let applicable = [];

	for (const record of orderedRecords) {
		const decision = nodeEligibility(record);

		if (!decision.applicable) {
			results.set(
				record.module,
				makeModuleResult({
					kind: record.kind,
					layer: record.layer,
					module: record.module,
					reason: decision.reason,
					state: "not_applicable",
				}),
			);
			continue;
		}

		const file = moduleFilePath(resolved.outDir, record.module);

		if (!file) {
			results.set(
				record.module,
				makeModuleResult({
					failures: [
						{
							message: `invalid module id: ${record.module}`,
							title: record.module,
							type: "load",
						},
					],
					kind: record.kind,
					layer: record.layer,
					module: record.module,
					state: "error",
				}),
			);
			continue;
		}

		if (!fs.existsSync(file)) {
			results.set(
				record.module,
				makeModuleResult({
					failures: [
						{
							message: `compiled module not found: ${toPosix(file)}`,
							title: record.module,
							type: "missing",
						},
					],
					kind: record.kind,
					layer: record.layer,
					module: record.module,
					state: "missing",
				}),
			);
			continue;
		}

		applicable.push({ file, record });
	}

	// Shard only runnable modules; host-inapplicable/missing entries are
	// reported by every shard and de-duplicated by `mergeShardReports`.
	if (shardCount > 1) {
		applicable = applicable.filter(
			(_entry, index) => index % shardCount === shardIndex,
		);
	}

	/** @type {Array<ReturnType<typeof makeModuleResult>>} */
	const missingEntries = missingRequested.map((requested) =>
		makeModuleResult({
			failures: [
				{
					message: `module not found in manifest: ${requested}`,
					title: requested,
					type: "missing",
				},
			],
			kind: "test",
			layer: deriveLayer(requested),
			module: requested,
			state: "missing",
		}),
	);

	const assemble = () => {
		report.modules = [
			// In a shard, runnable modules owned by another shard have no result
			// here and are omitted; non-runnable entries have a result in every
			// shard.
			...orderedRecords
				.filter((record) => results.has(record.module))
				.map((record) => results.get(record.module)),
			...missingEntries,
		];
	};

	if (manifest.modules.length === 0) {
		report.errors.push(
			`manifest lists no test modules: ${toPosix(resolved.manifestPath)}`,
		);
	}

	if (applicable.length === 0) {
		assemble();

		if (
			report.errors.length === 0 &&
			missingEntries.length === 0 &&
			!report.modules.some((module) => module.state !== "not_applicable")
		) {
			// Either every selected module is host-inapplicable (expected empty)
			// or nothing was selected; the latter is already caught above.
		}

		finalizeReport(report);

		return { exitCode: report.ok ? 0 : 1, report };
	}

	let Mocha;

	try {
		Mocha = await loadMocha();
	} catch (error) {
		const described = describeError(error);

		for (const { record } of applicable) {
			results.set(
				record.module,
				makeModuleResult({
					failures: [
						{
							message: described.message,
							title: record.module,
							type: "load",
						},
					],
					kind: record.kind,
					layer: record.layer,
					module: record.module,
					state: "error",
				}),
			);
		}

		report.errors.push(described.message);
		assemble();
		finalizeReport(report);

		return { exitCode: 1, report };
	}

	const version = mochaVersion();

	if (version) {
		report.mochaVersion = version;
	}

	// Validate the shared Mocha options once (for example a malformed grep
	// regex) before preparing fixtures or loading any module. Each module gets
	// its own instance later with the same options.
	try {
		new Mocha({
			color: process.stdout.isTTY === true,
			failZero: false,
			grep: grep ?? undefined,
			reporter: reporter === "none" ? NoopReporter : reporter,
			timeout,
			ui: "tdd",
		});
	} catch (error) {
		const described = describeError(error);
		report.errors.push(`cannot configure Mocha: ${described.message}`);

		for (const { record } of applicable) {
			results.set(
				record.module,
				makeModuleResult({
					failures: [
						{
							message: `not run: ${described.message}`,
							title: record.module,
							type: "load",
						},
					],
					kind: record.kind,
					layer: record.layer,
					module: record.module,
					state: "error",
				}),
			);
		}

		assemble();
		finalizeReport(report);

		return { exitCode: 2, report };
	}

	const globals = resolveVSCodeGlobals(
		repoRoot,
		resolved.outDir,
		resolved.outRoot,
		{ fixtureRoot: true },
	);

	if (!globals.productPath) {
		report.warnings.push(
			"product.json not found; _VSCODE_PRODUCT_JSON is an empty object",
		);
	}

	if (!globals.packagePath) {
		report.warnings.push(
			"package.json not found; _VSCODE_PACKAGE_JSON is an empty object",
		);
	}

	installNodeGlobals(globals);

	const stagedRoot = stagedRootFor(resolved.outRoot);
	/** Upstream tests use process.cwd() as the repo root; the fixture root is
	 * the prepared repo-shaped root with src/build/resources/out. */
	const fixtureRoot = globals.fixture?.root ?? null;
	const runtime = readTestRuntime(stagedRoot);
	if (runtime) {
		report.testRuntime = {
			digest: typeof runtime.digest === "string" ? runtime.digest : null,
			fixtures: Array.isArray(runtime.fixtures?.files)
				? runtime.fixtures.files.length
				: 0,
			packages: Array.isArray(runtime.modules?.entries)
				? runtime.modules.entries.length
				: 0,
			schema: runtime.schema ?? 1,
			unavailable:
				runtime.unavailable && typeof runtime.unavailable === "object"
					? Object.keys(runtime.unavailable).length
					: 0,
		};
	}
	const runtimeModulesDir = runtime
		? path.resolve(
				stagedRoot,
				runtime.modules?.root ?? "test-runtime/node_modules",
			)
		: null;
	/** @type {{ deregister: () => void } | null} */
	let runtimeResolver = null;

	if (runtimeModulesDir && fs.existsSync(runtimeModulesDir)) {
		runtimeResolver = installTestRuntimeResolver({
			outDir: resolved.outDir,
			parentRoots: [
				resolved.outRoot,
				path.join(stagedRoot, "node_modules"),
				path.join(stagedRoot, "extensions"),
				globals.fixture?.root,
			],
			runtimeModulesDir,
		});

		if (!runtimeResolver) {
			report.warnings.push(
				"test-runtime packages are staged but this Node runtime has no module.registerHooks; bare-import fallback is disabled",
			);
		}
	}

	/** @type {Array<{ kind: string, message: string, stack?: string }>} */
	const processErrors = [];
	/** @type {Array<{ message: string, stack?: string }>} */
	const unexpectedErrors = [];
	/** @type {{ suppressed: number }} */
	const cancellationNoise = { suppressed: 0 };
	/**
	 * Mocha's Runner listens for Node's `unhandledRejection` and re-emits it
	 * on `process` so host listeners see it. Track the promise identity so
	 * each rejected promise is handled once (the original Node event plus
	 * Mocha's re-emit both arrive here).
	 * @type {WeakSet<object>}
	 */
	const seenRejections = new WeakSet();

	const onUncaught = (error) => {
		const described = describeError(error);
		processErrors.push({ kind: "uncaughtException", ...described });
	};

	const onUnhandled = (reason, promise) => {
		if (promise && typeof promise === "object") {
			if (seenRejections.has(promise)) {
				return;
			}

			seenRejections.add(promise);
		}

		if (isBenignCancellation(reason)) {
			cancellationNoise.suppressed++;
			return;
		}

		const described = describeError(reason);
		processErrors.push({ kind: "unhandledRejection", ...described });
	};

	process.on("uncaughtException", onUncaught);
	process.on("unhandledRejection", onUnhandled);

	try {
		// Upstream installs the product unexpected-error handler so errors swallowed
		// by VS Code's error handler still fail the run. Do the same when the
		// compiled product tree provides it.
		const productErrorsPath = path.join(
			resolved.outDir,
			"base",
			"common",
			"errors.js",
		);

		if (fs.existsSync(productErrorsPath)) {
			try {
				const errorsModule = await import(
					pathToFileURL(productErrorsPath).href
				);

				if (
					typeof errorsModule.setUnexpectedErrorHandler === "function"
				) {
					errorsModule.setUnexpectedErrorHandler((error) => {
						unexpectedErrors.push(describeError(error));
					});
				}
			} catch (error) {
				report.warnings.push(
					`could not install the product unexpected-error handler: ${describeError(error).message}`,
				);
			}
		}

		const moduleMochaOptions = {
			color: process.stdout.isTTY === true,
			failZero: false,
			grep: grep ?? undefined,
			reporter: reporter === "none" ? NoopReporter : reporter,
			timeout,
			ui: "tdd",
		};

		/**
		 * Root-level hooks registered by shared helper modules at import time
		 * (for example `snapshot.js` calls `setup`/`teardown` at top level).
		 * Node caches helper modules across test files, so only the first
		 * importer's fresh Mocha instance receives those hooks. Upstream's
		 * single Mocha puts them on the root suite where they apply to every
		 * test, so collect them across instances and re-apply the ordered set
		 * to each module's root suite before running.
		 */
		const ROOT_HOOK_KINDS = [
			["_beforeAll", "beforeAll"],
			["_beforeEach", "beforeEach"],
			["_afterAll", "afterAll"],
			["_afterEach", "afterEach"],
		];
		/** @type {Map<string, Array<{ title: string, fn: Function }>>} */
		const rootHooks = new Map(
			ROOT_HOOK_KINDS.map(([arrayName]) => [arrayName, []]),
		);

		/** @param {any} moduleMocha */
		const collectRootHooks = (moduleMocha) => {
			const root = moduleMocha.suite;

			for (const [arrayName] of ROOT_HOOK_KINDS) {
				const hooks = Array.isArray(root[arrayName])
					? root[arrayName]
					: [];

				for (const hook of hooks) {
					if (typeof hook?.fn === "function") {
						rootHooks.get(arrayName).push({
							fn: hook.fn,
							title: String(hook.title ?? ""),
						});
					}
				}
			}
		};

		// Some upstream test files import another `.test.js` file for helper
		// exports (e.g. `getBracketPairsInRange.test` imports `tokenizer.test`,
		// `nodejsWatcher.test` imports `parcelWatcher.test`). With Node's ESM
		// cache the imported file's top-level `suite()` would register its tests
		// into the importer's Mocha instance and the imported module's own turn
		// would find the module cached and register nothing. Pre-evaluate those
		// imported test modules in a throwaway Mocha (so the importer sees only
		// cached exports), then import each with a distinct URL on its own turn
		// so its tests register in its own instance.
		/** @type {Set<string>} */
		const importedTestModules = new Set();
		const applicableIDs = new Set(
			applicable.map(({ record }) => record.module),
		);

		for (const { record, file } of applicable) {
			let source;

			try {
				source = fs.readFileSync(file, "utf8");
			} catch {
				continue;
			}

			const importPattern =
				/(?:from\s+|import\s*\(\s*)["']([^"']+\.test\.js)["']/g;
			let match;

			while ((match = importPattern.exec(source))) {
				const specifier = match[1];

				if (!specifier.startsWith(".")) {
					continue;
				}

				const resolvedID = `vs/${toPosix(
					path.relative(
						resolved.outDir,
						path.resolve(path.dirname(file), specifier),
					),
				).replace(/\.js$/, "")}`;

				if (
					resolvedID !== record.module &&
					applicableIDs.has(resolvedID)
				) {
					importedTestModules.add(resolvedID);
				}
			}
		}

		for (const { record, file } of applicable) {
			if (!importedTestModules.has(record.module)) {
				continue;
			}

			/** @type {any} */
			let quarantineMocha;

			try {
				quarantineMocha = new Mocha({ ...moduleMochaOptions });
			} catch {
				continue;
			}

			try {
				quarantineMocha.suite.emit(
					Mocha.Suite.constants.EVENT_FILE_PRE_REQUIRE,
					globalThis,
					record.module,
					quarantineMocha,
				);
				const loaded = await withWorkingDirectory(
					fixtureRoot,
					() => import(pathToFileURL(path.resolve(file)).href),
				);
				quarantineMocha.suite.emit(
					Mocha.Suite.constants.EVENT_FILE_REQUIRE,
					loaded,
					record.module,
					quarantineMocha,
				);
				quarantineMocha.suite.emit(
					Mocha.Suite.constants.EVENT_FILE_POST_REQUIRE,
					globalThis,
					record.module,
					quarantineMocha,
				);
			} catch {
				// The module's own turn re-evaluates it and reports the error.
			}

			collectRootHooks(quarantineMocha);
		}

		/**
		 * Load one module into its own Mocha instance. The fresh instance owns
		 * a private TDD suite stack and hook tree, so a throw during
		 * registration can neither leak into nor abort another module.
		 *
		 * @param {any} record
		 * @param {string} file
		 */
		const loadModule = async (record, file) => {
			const moduleID = record.module;
			/** @type {any} */
			let moduleMocha;

			try {
				moduleMocha = new Mocha({ ...moduleMochaOptions });
			} catch (error) {
				const described = describeError(error);

				results.set(
					moduleID,
					makeModuleResult({
						failures: [
							{
								message: `cannot configure Mocha: ${described.message}`,
								title: moduleID,
								type: "load",
							},
						],
						kind: record.kind,
						layer: record.layer,
						module: moduleID,
						state: "error",
					}),
				);
				return null;
			}

			const absoluteFile = path.resolve(file);

			try {
				// Upstream emits the module-relative id (no `.js`) as `file`; the
				// TDD interface records it as `test.file`, which the snapshot
				// helper splits into path segments under `<file root>/../src`.
				moduleMocha.suite.emit(
					Mocha.Suite.constants.EVENT_FILE_PRE_REQUIRE,
					globalThis,
					moduleID,
					moduleMocha,
				);
				const loaded = await import(
					`${pathToFileURL(absoluteFile).href}${importedTestModules.has(moduleID) ? "?land-test-own=1" : ""}`
				);
				moduleMocha.suite.emit(
					Mocha.Suite.constants.EVENT_FILE_REQUIRE,
					loaded,
					moduleID,
					moduleMocha,
				);
				moduleMocha.suite.emit(
					Mocha.Suite.constants.EVENT_FILE_POST_REQUIRE,
					globalThis,
					moduleID,
					moduleMocha,
				);
			} catch (error) {
				// Registration failed: record a load error and never run the
				// module's partial suite (its TDD stack is already corrupted).
				const described = describeError(error);
				/** @type {Record<string, unknown>} */
				const failure = {
					message: described.message,
					title: moduleID,
					type: "load",
				};

				if (described.stack) {
					failure.stack = described.stack;
				}

				results.set(
					moduleID,
					makeModuleResult({
						failures: [failure],
						kind: record.kind,
						layer: record.layer,
						module: moduleID,
						state: "error",
					}),
				);
				// A failing module may still have imported shared helper modules
				// whose top-level root hooks must apply to the rest of the run.
				collectRootHooks(moduleMocha);
				return;
			}

			collectRootHooks(moduleMocha);
			return { moduleMocha, record };
		};

		/**
		 * Run one loaded module in its own Mocha instance. Every pass, pending
		 * and fail event comes from this instance only, so stats reflect exactly
		 * the tests registered by this module.
		 *
		 * @param {{ moduleMocha: any, record: any }} loadedModule
		 */
		const runLoadedModule = async ({ moduleMocha, record }) => {
			const moduleID = record.module;

			/** @type {{ passed: number, failed: number, pending: number, failures: Array<Record<string, unknown>>, tests: Array<{ title: string, state: string, durationMs: number }>, durationMs: number }} */
			const entry = {
				durationMs: 0,
				failed: 0,
				failures: [],
				passed: 0,
				pending: 0,
				tests: [],
			};
			/** @type {WeakMap<object, { title: string, state: string, durationMs: number }>} */
			const testEntries = new WeakMap();
			/** @type {WeakSet<object>} */
			const passedTests = new WeakSet();
			/** @type {any} */
			let runner;
			let settled = false;
			let timedOut = false;
			/** @type {string | null} */
			let timedOutAt = null;
			const trace = process.env.LAND_TEST_TRACE_MODULES === "1";
			const startedAt = Date.now();
			const watchdogOverride = Number(
				process.env.LAND_TEST_WATCHDOG_MS ?? "",
			);
			const watchdogLimit =
				Number.isFinite(watchdogOverride) && watchdogOverride > 0
					? watchdogOverride
					: null;

			if (trace) {
				process.stderr.write(`land-test[node] start ${moduleID}\n`);
			}

			try {
				await new Promise((resolve, reject) => {
					/** @type {ReturnType<typeof setInterval> | null} */
					let watchdog = null;
					const baseTimeout = timeout > 0 ? timeout : 5000;
					let lastActivity = Date.now();
					const touch = () => {
						lastActivity = Date.now();
					};

					try {
						runner = moduleMocha.run((failures) => {
							if (settled) {
								return;
							}

							settled = true;

							if (watchdog) {
								clearInterval(watchdog);
							}

							resolve(failures);
						});
					} catch (error) {
						reject(error);
						return;
					}

					// Reset the inactivity watchdog on every runner event. Mocha's
					// own per-test timeout cannot fire when a hook/test disables it
					// or an async step never settles; this keeps one stuck module
					// from hanging the whole lane.
					for (const eventName of [
						"test",
						"test end",
						"hook",
						"hook end",
						"suite",
						"suite end",
						"pass",
						"pending",
						"fail",
						"retry",
					]) {
						runner.on(eventName, touch);
					}

					watchdog = setInterval(
						() => {
							if (settled) {
								return;
							}

							let effective = baseTimeout;
							const runnable =
								runner.test ?? runner.currentRunnable;

							try {
								const value = runnable?.timeout?.();

								if (typeof value === "number" && value > 0) {
									effective = Math.max(baseTimeout, value);
								}
							} catch {
								// keep the base timeout
							}

							const limit =
								watchdogLimit ??
								Math.max(effective + 10000, 15000);

							if (Date.now() - lastActivity <= limit) {
								return;
							}

							settled = true;
							timedOut = true;
							timedOutAt =
								typeof runnable?.fullTitle === "function"
									? runnable.fullTitle()
									: null;

							try {
								runner.abort?.();
							} catch {
								// best effort
							}

							try {
								runner.dispose?.();
							} catch {
								// best effort
							}

							resolve(undefined);
						},
						watchdogLimit ? 100 : 1000,
					);
					watchdog.unref?.();

					runner.on("pass", (test) => {
						if (settled) {
							return;
						}

						entry.passed++;
						entry.durationMs +=
							typeof test.duration === "number" &&
							test.duration > 0
								? test.duration
								: 0;
						passedTests.add(test);

						if (includeTests) {
							const item = {
								durationMs: test.duration ?? 0,
								state: "passed",
								title: test.fullTitle(),
							};
							entry.tests.push(item);
							testEntries.set(test, item);
						}
					});

					runner.on("pending", (test) => {
						if (settled) {
							return;
						}

						entry.pending++;

						if (includeTests) {
							const item = {
								durationMs: 0,
								state: "pending",
								title: test.fullTitle(),
							};
							entry.tests.push(item);
							testEntries.set(test, item);
						}
					});

					runner.on("fail", (runnable, error) => {
						if (settled) {
							return;
						}

						const described = describeError(error);
						const title =
							typeof runnable.fullTitle === "function"
								? runnable.fullTitle()
								: String(runnable.title ?? "unknown");

						if (
							runnable.type === "test" &&
							passedTests.has(runnable)
						) {
							// A test that passed and then failed in teardown is
							// reported both ways.
							entry.passed = Math.max(0, entry.passed - 1);
							passedTests.delete(runnable);
						}

						entry.failed++;

						/** @type {Record<string, unknown>} */
						const failure = {
							message: described.message,
							title,
							type: runnable.type === "hook" ? "hook" : "test",
						};

						if (described.stack) {
							failure.stack = described.stack;
						}

						entry.failures.push(failure);

						if (includeTests && runnable.type === "test") {
							const item = testEntries.get(runnable);

							if (item) {
								item.state = "failed";
								item.durationMs =
									runnable.duration ?? item.durationMs;
							} else {
								entry.tests.push({
									durationMs: runnable.duration ?? 0,
									state: "failed",
									title,
								});
							}
						}
					});

					runner.once("end", () => {
						if (watchdog) {
							clearInterval(watchdog);
						}

						if (typeof runner.dispose === "function") {
							runner.dispose();
						}
					});
				});
			} catch (error) {
				if (trace) {
					process.stderr.write(
						`land-test[node] error ${moduleID} ${describeError(error).message}\n`,
					);
				}

				const described = describeError(error);
				/** @type {Record<string, unknown>} */
				const failure = {
					message: `Mocha failed to run module: ${described.message}`,
					title: moduleID,
					type: "load",
				};

				if (described.stack) {
					failure.stack = described.stack;
				}

				results.set(
					moduleID,
					makeModuleResult({
						failures: [failure],
						kind: record.kind,
						layer: record.layer,
						module: moduleID,
						state: "error",
					}),
				);
				return;
			}

			if (timedOut) {
				const message = `module made no test progress within the watchdog window${timedOutAt ? ` while running "${timedOutAt}"` : ""}; aborted`;
				const failures = [
					...entry.failures,
					{ message, title: moduleID, type: "timeout" },
				];

				results.set(
					moduleID,
					makeModuleResult({
						durationMs: Date.now() - startedAt,
						failed: entry.failed + 1,
						failures,
						kind: record.kind,
						layer: record.layer,
						module: moduleID,
						passed: entry.passed,
						pending: entry.pending,
						state: "failed",
					}),
				);

				if (trace) {
					process.stderr.write(
						`land-test[node] timeout ${moduleID} ${message}\n`,
					);
				}

				return;
			}

			/** @type {string} */
			let state;
			/** @type {string | null} */
			let reason = null;

			if (entry.failed > 0) {
				state = "failed";
			} else if (entry.passed + entry.pending === 0) {
				if (grep !== null) {
					state = "filtered";
					reason = `grep matched no tests in module (grep: ${grep})`;
				} else {
					const benignReason = benignEmptyReason(moduleID);

					if (benignReason) {
						// Upstream does not fail a module that registers no tests.
						// Only the documented benign modules get the non-failing
						// state; unlisted zero-test modules remain `empty`.
						state = "not_applicable";
						reason = benignReason;
					} else {
						state = "empty";
						entry.failures.push({
							message: "module registered no tests",
							title: moduleID,
							type: "empty",
						});
					}
				}
			} else if (entry.passed === 0 && entry.pending > 0) {
				state = "pending";
			} else {
				state = "passed";
			}

			results.set(
				moduleID,
				makeModuleResult({
					durationMs: entry.durationMs,
					failed: entry.failed,
					failures: entry.failures,
					kind: record.kind,
					layer: record.layer,
					module: moduleID,
					passed: entry.passed,
					pending: entry.pending,
					reason,
					state,
					tests: includeTests ? entry.tests : undefined,
				}),
			);

			if (trace) {
				process.stderr.write(
					`land-test[node] done ${moduleID} state=${state} passed=${entry.passed} failed=${entry.failed} pending=${entry.pending} ms=${Date.now() - startedAt}\n`,
				);
			}
		};

		/** @type {Array<{ moduleMocha: any, record: any }>} */
		const loadedModules = [];

		for (const { record, file } of applicable) {
			const loadedModule = await withWorkingDirectory(fixtureRoot, () =>
				loadModule(record, file),
			);

			if (loadedModule) {
				loadedModules.push(loadedModule);
			}
		}

		// Re-apply the collected root hooks to every module's root suite in the
		// order they were first registered while loading modules.
		for (const { moduleMocha } of loadedModules) {
			const root = moduleMocha.suite;

			for (const [arrayName, method] of ROOT_HOOK_KINDS) {
				root[arrayName] = [];

				for (const hook of rootHooks.get(arrayName)) {
					root[method](hook.title, hook.fn);
				}
			}
		}

		for (const loadedModule of loadedModules) {
			await withWorkingDirectory(fixtureRoot, () =>
				runLoadedModule(loadedModule),
			);
		}
	} finally {
		runtimeResolver?.deregister?.();
		process.removeListener("uncaughtException", onUncaught);
		process.removeListener("unhandledRejection", onUnhandled);
		globals.cleanup?.();
	}

	assemble();

	const failureMessages = new Set(
		report.modules.flatMap((module) =>
			module.failures.map((failure) => String(failure.message ?? "")),
		),
	);
	const reportedErrors = new Set();

	for (const unexpected of unexpectedErrors) {
		const line = `unexpected error: ${unexpected.message}`;

		if (
			!failureMessages.has(unexpected.message) &&
			!reportedErrors.has(line)
		) {
			reportedErrors.add(line);
			report.errors.push(line);
		}
	}

	for (const processError of processErrors) {
		const line = `${processError.kind}: ${processError.message}`;

		if (
			!failureMessages.has(processError.message) &&
			!reportedErrors.has(line)
		) {
			reportedErrors.add(line);
			report.errors.push(line);
		}
	}

	if (cancellationNoise.suppressed > 0) {
		report.warnings.push(
			`suppressed ${cancellationNoise.suppressed} benign unhandledRejection(s) with message "Canceled"`,
		);
	}

	/**
	 * Declarative post-run applicability overlay: classify only the named
	 * failed tests as not_applicable, preserve every other failure and pass,
	 * then recompute totals. A malformed/missing profile degrades to a warning
	 * and masks nothing (the original failures stay failures).
	 *
	 * @type {ReturnType<typeof applyApplicability> | null}
	 */
	let overlay = null;

	if (applicability !== false) {
		const profilePath = profilePathOption
			? path.resolve(repoRoot, profilePathOption)
			: applicabilityProfilePath();

		try {
			const profile = loadApplicabilityProfile(profilePath);

			overlay = applyApplicability(report.modules, {
				...applicabilityContext,
				outDir: applicabilityContext.outDir ?? resolved.outDir,
				profilePath,
				repoRoot: applicabilityContext.repoRoot ?? repoRoot,
				variant:
					applicabilityContext.variant !== undefined
						? applicabilityContext.variant
						: (variant ?? null),
			});
			report.modules = overlay.modules;
			report.warnings.push(...overlay.warnings);
			report.applicability = {
				digest: applicabilityProfileDigest(profilePath),
				matched: overlay.matched.length,
				profile: profile.profile ?? null,
				schema: profile.schema ?? APPLICABILITY_SCHEMA,
			};
		} catch (error) {
			report.warnings.push(
				`applicability overlay skipped: ${describeError(error).message}`,
			);
		}
	}

	const selectedTests = report.modules.reduce(
		(total, module) =>
			total + module.passed + module.failed + module.pending,
		0,
	);
	const allNotApplicable =
		report.modules.length > 0 &&
		report.modules.every((module) => module.state === "not_applicable");
	const hasFailingModule = report.modules.some((module) =>
		["failed", "error", "missing", "empty"].includes(module.state),
	);

	// A shard with no runnable modules is merged by the parent orchestrator,
	// which owns the global zero-selection decision.
	if (shardCount === 1 && selectedTests === 0 && !allNotApplicable) {
		if (grep !== null) {
			report.errors.push(`grep ${JSON.stringify(grep)} matched no tests`);
		} else if (!hasFailingModule) {
			report.errors.push("no tests were selected");
		}
	}

	finalizeReport(report);

	if (overlay) {
		report.totals = mergeTotalsPatch(report.totals, overlay.totalsPatch);
	}

	return { exitCode: report.ok ? 0 : 1, report };
}
