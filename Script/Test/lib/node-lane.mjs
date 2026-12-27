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
import os from "node:os";
import path from "node:path";
import { createRequire } from "node:module";
import { pathToFileURL } from "node:url";
import { nodeEligibility } from "./eligibility.mjs";
import {
	deriveLayer,
	loadManifest,
	ManifestError,
	moduleFilePath,
	normalizeModuleId,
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
function readJson(file) {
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
	].some((relative) => fs.existsSync(path.join(outDir, ...relative.split("/"))));
}

/**
 * Build a throwaway repo-shaped fixture root for the Node lane.
 *
 * Layout (all under a fresh temp directory, removed by `cleanup()`):
 *
 * - `out` -> staged out tree (contains `vs/` and `nls.messages.json`)
 * - `node_modules` -> staged `node_modules` (when present)
 * - `extensions` -> staged `extensions` (when present)
 * - `build` -> upstream Editor `build` (policy data read by agentHost tests)
 * - `product.json`, `package.json` -> copies from the staged root
 * - `src/vs/...` -> read-only links to the upstream source tree; the
 *   diffing fixtures directory is copied fresh for this run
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
		const stagedRoot =
			path.basename(outRoot).toLowerCase() === "out"
				? path.dirname(outRoot)
				: outRoot;
		const stagedNodeModules = path.join(stagedRoot, "node_modules");

		if (fs.existsSync(stagedNodeModules)) {
			linkDirectory(stagedNodeModules, path.join(root, "node_modules"));
		}

		const stagedExtensions = path.join(stagedRoot, "extensions");

		if (fs.existsSync(stagedExtensions)) {
			linkDirectory(stagedExtensions, path.join(root, "extensions"));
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

		if (fs.existsSync(path.join(fixtureSrc, "vs"))) {
			sourceRoot = fixtureSrc;
			templateVs = path.join(fixtureSrc, "vs");
		} else if (
			looksLikeUpstreamOut(outDir) &&
			fs.existsSync(path.join(upstreamSrc, "vs"))
		) {
			sourceRoot = upstreamSrc;
			templateVs = path.join(upstreamSrc, "vs");
		}

		const srcDir = path.join(root, "src");

		fs.mkdirSync(srcDir, { recursive: true });

		if (templateVs) {
			linkSourceTree(templateVs, srcDir);
		}

		const overlayDir = path.join(root, ".overlay");
		const fileRootUrl = pathToFileURL(runOutRoot).href.endsWith("/")
			? pathToFileURL(runOutRoot).href
			: `${pathToFileURL(runOutRoot).href}/`;

		return {
			cleanup() {
				fs.rmSync(root, { force: true, recursive: true });
			},
			fileRootUrl,
			outDir: runOutRoot,
			overlayDir,
			root,
			sourceRoot,
			srcDir,
		};
	} catch (error) {
		fs.rmSync(root, { force: true, recursive: true });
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
		tombstone: path.join(fixture.overlayDir, ".deleted", "src", ...segments),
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
export function resolveVscodeGlobals(repoRoot, vsDir, outRoot, options = {}) {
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
	let packageJson;

	for (const candidate of productCandidates) {
		const json = readJson(candidate);

		if (json && typeof json === "object") {
			product = { json, path: candidate };
			break;
		}
	}

	for (const candidate of packageCandidates) {
		const json = readJson(candidate);

		if (json && typeof json === "object") {
			packageJson = { json, path: candidate };
			break;
		}
	}

	const nlsPath = path.join(outRoot, "nls.messages.json");
	const nlsMessages = fs.existsSync(nlsPath) ? readJson(nlsPath) : undefined;
	const fixture =
		options.fixtureRoot === true
			? prepareFixtureRoot({ outDir: vsDir, outRoot, repoRoot })
			: null;

	return {
		cleanup: fixture ? () => fixture.cleanup() : undefined,
		fixture,
		fileRootUrl: fixture ? fixture.fileRootUrl : pathToFileURL(outRoot).href,
		nlsMessages,
		outRoot,
		packageJson: packageJson?.json ?? {},
		packagePath: packageJson?.path ?? null,
		productJson: product?.json ?? {},
		productPath: product?.path ?? null,
	};
}

/**
 * Install the upstream Node runner globals on `globalThis`.
 *
 * @param {ReturnType<typeof resolveVscodeGlobals>} globals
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

		await fs.promises.mkdir(path.dirname(info.overlay), { recursive: true });
		await fs.promises.rm(info.tombstone, { force: true });
		return fs.promises.writeFile(info.overlay, contents);
	};

	/** @param {string} dir */
	const mkdirP = async (dir) => {
		const info = overlayFor(fixture, dir);
		return fs.promises.mkdir(info ? info.overlay : dir, { recursive: true });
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

		return [
			...new Set([...shared, ...overlay]),
		].filter((name) => !deleted.has(name));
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
		_VSCODE_FILE_ROOT: globals.fileRootUrl,
		_VSCODE_PACKAGE_JSON: globals.packageJson,
		_VSCODE_PRODUCT_JSON: globals.productJson,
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
			const parsed = readJson(candidate);

			if (parsed?.name === "mocha" && typeof parsed.version === "string") {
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
 * @returns {{ selectedIds: Set<string> | null, missingRequested: string[] }}
 */
export function selectModules(manifest, filters = []) {
	if (!Array.isArray(filters) || filters.length === 0) {
		return { missingRequested: [], selectedIds: null };
	}

	const byId = new Map(
		manifest.modules.map((record) => [record.module, record]),
	);
	/** @type {Set<string>} */
	const selectedIds = new Set();
	/** @type {string[]} */
	const missingRequested = [];

	for (const rawFilter of filters) {
		for (const part of String(rawFilter).split(",")) {
			const requested = normalizeModuleId(part);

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
				.map((candidate) => byId.get(candidate))
				.find(Boolean);

			if (found) {
				selectedIds.add(found.module);
			} else if (!missingRequested.includes(requested)) {
				missingRequested.push(requested);
			}
		}
	}

	return { missingRequested, selectedIds };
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
	} = options;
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

	if (!versionCheck.ok) {
		report.errors.push(versionCheck.message);
		finalizeReport(report);

		return { exitCode: 1, report };
	}

	const { selectedIds, missingRequested } = selectModules(
		manifest,
		moduleFilters,
	);
	const orderedRecords = manifest.modules.filter(
		(record) => selectedIds === null || selectedIds.has(record.module),
	);
	/** @type {Map<string, ReturnType<typeof makeModuleResult>>} */
	const results = new Map();
	/** @type {Array<{ record: any, file: string }>} */
	const applicable = [];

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
			...orderedRecords.map((record) => results.get(record.module)),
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

	const globals = resolveVscodeGlobals(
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

	/** @type {Array<{ kind: string, message: string, stack?: string }>} */
	const processErrors = [];
	/** @type {Array<{ message: string, stack?: string }>} */
	const unexpectedErrors = [];

	const onUncaught = (error) => {
		const described = describeError(error);
		processErrors.push({ kind: "uncaughtException", ...described });
	};

	const onUnhandled = (reason) => {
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

				if (typeof errorsModule.setUnexpectedErrorHandler === "function") {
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
				const hooks = Array.isArray(root[arrayName]) ? root[arrayName] : [];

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
		const applicableIds = new Set(applicable.map(({ record }) => record.module));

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

				const resolvedId = `vs/${toPosix(
					path.relative(
						resolved.outDir,
						path.resolve(path.dirname(file), specifier),
					),
				).replace(/\.js$/, "")}`;

				if (
					resolvedId !== record.module &&
					applicableIds.has(resolvedId)
				) {
					importedTestModules.add(resolvedId);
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
				const loaded = await import(pathToFileURL(path.resolve(file)).href);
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
			const moduleId = record.module;
			/** @type {any} */
			let moduleMocha;

			try {
				moduleMocha = new Mocha({ ...moduleMochaOptions });
			} catch (error) {
				const described = describeError(error);

				results.set(
					moduleId,
					makeModuleResult({
						failures: [
							{
								message: `cannot configure Mocha: ${described.message}`,
								title: moduleId,
								type: "load",
							},
						],
						kind: record.kind,
						layer: record.layer,
						module: moduleId,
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
					moduleId,
					moduleMocha,
				);
				const loaded = await import(
					`${pathToFileURL(absoluteFile).href}${importedTestModules.has(moduleId) ? "?land-test-own=1" : ""}`
				);
				moduleMocha.suite.emit(
					Mocha.Suite.constants.EVENT_FILE_REQUIRE,
					loaded,
					moduleId,
					moduleMocha,
				);
				moduleMocha.suite.emit(
					Mocha.Suite.constants.EVENT_FILE_POST_REQUIRE,
					globalThis,
					moduleId,
					moduleMocha,
				);
			} catch (error) {
				// Registration failed: record a load error and never run the
				// module's partial suite (its TDD stack is already corrupted).
				const described = describeError(error);
				/** @type {Record<string, unknown>} */
				const failure = {
					message: described.message,
					title: moduleId,
					type: "load",
				};

				if (described.stack) {
					failure.stack = described.stack;
				}

				results.set(
					moduleId,
					makeModuleResult({
						failures: [failure],
						kind: record.kind,
						layer: record.layer,
						module: moduleId,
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
			const moduleId = record.module;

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
				process.stderr.write(`land-test[node] start ${moduleId}\n`);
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

					watchdog = setInterval(() => {
						if (settled) {
							return;
						}

						let effective = baseTimeout;
						const runnable = runner.test ?? runner.currentRunnable;

						try {
							const value = runnable?.timeout?.();

							if (typeof value === "number" && value > 0) {
								effective = Math.max(baseTimeout, value);
							}
						} catch {
							// keep the base timeout
						}

						const limit =
							watchdogLimit ?? Math.max(effective + 10000, 15000);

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
					}, watchdogLimit ? 100 : 1000);
					watchdog.unref?.();

					runner.on("pass", (test) => {
						if (settled) {
							return;
						}

						entry.passed++;
						entry.durationMs +=
							typeof test.duration === "number" && test.duration > 0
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

						if (runnable.type === "test" && passedTests.has(runnable)) {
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
						`land-test[node] error ${moduleId} ${describeError(error).message}\n`,
					);
				}

				const described = describeError(error);
				/** @type {Record<string, unknown>} */
				const failure = {
					message: `Mocha failed to run module: ${described.message}`,
					title: moduleId,
					type: "load",
				};

				if (described.stack) {
					failure.stack = described.stack;
				}

				results.set(
					moduleId,
					makeModuleResult({
						failures: [failure],
						kind: record.kind,
						layer: record.layer,
						module: moduleId,
						state: "error",
					}),
				);
				return;
			}

			if (timedOut) {
				const message = `module made no test progress within the watchdog window${timedOutAt ? ` while running "${timedOutAt}"` : ""}; aborted`;
				const failures = [
					...entry.failures,
					{ message, title: moduleId, type: "timeout" },
				];

				results.set(
					moduleId,
					makeModuleResult({
						durationMs: Date.now() - startedAt,
						failed: entry.failed + 1,
						failures,
						kind: record.kind,
						layer: record.layer,
						module: moduleId,
						passed: entry.passed,
						pending: entry.pending,
						state: "failed",
					}),
				);

				if (trace) {
					process.stderr.write(
						`land-test[node] timeout ${moduleId} ${message}\n`,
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
					state = "empty";
					entry.failures.push({
						message: "module registered no tests",
						title: moduleId,
						type: "empty",
					});
				}
			} else if (entry.passed === 0 && entry.pending > 0) {
				state = "pending";
			} else {
				state = "passed";
			}

			results.set(
				moduleId,
				makeModuleResult({
					durationMs: entry.durationMs,
					failed: entry.failed,
					failures: entry.failures,
					kind: record.kind,
					layer: record.layer,
					module: moduleId,
					passed: entry.passed,
					pending: entry.pending,
					reason,
					state,
					tests: includeTests ? entry.tests : undefined,
				}),
			);

			if (trace) {
				process.stderr.write(
					`land-test[node] done ${moduleId} state=${state} passed=${entry.passed} failed=${entry.failed} pending=${entry.pending} ms=${Date.now() - startedAt}\n`,
				);
			}
		};

		/** @type {Array<{ moduleMocha: any, record: any }>} */
		const loadedModules = [];

		for (const { record, file } of applicable) {
			const loadedModule = await loadModule(record, file);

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
			await runLoadedModule(loadedModule);
		}
	} finally {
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

	for (const unexpected of unexpectedErrors) {
		if (!failureMessages.has(unexpected.message)) {
			report.errors.push(`unexpected error: ${unexpected.message}`);
		}
	}

	for (const processError of processErrors) {
		if (!failureMessages.has(processError.message)) {
			report.errors.push(`${processError.kind}: ${processError.message}`);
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

	if (selectedTests === 0 && !allNotApplicable) {
		if (grep !== null) {
			report.errors.push(`grep ${JSON.stringify(grep)} matched no tests`);
		} else if (!hasFailingModule) {
			report.errors.push("no tests were selected");
		}
	}

	finalizeReport(report);

	return { exitCode: report.ok ? 0 : 1, report };
}
