/**
 * # Script/Test/lib/manifest.mjs: read and normalise the staged test manifest
 *
 * Classification: test-harness mechanism reading Rest's external
 * `land-test/manifest.json` wire shape (schema 1/2); it normalises harness input
 * and owns no first-party Container rows.
 *
 * ## Contract
 *
 * - `parseManifest(text, { source }) -> Manifest`: tolerant, versioned reader
 *   for `<out>/vs/land-test/manifest.json` (Rest `Test::Stage::Manifest`, schema
 *   1) and the likely schema-2 extensions (`id` instead of `module`, explicit
 *   host eligibility on a module, string-only module entries).
 * - `loadManifest(path) -> Manifest`: reads a manifest file and parses it.
 * - `resolveOut(out, cwd) -> { outDir, outRoot, manifestPath }`: finds the
 *   manifest for a compiled `out/vs` or packaged `Static/Application/vs`
 *   directory (and for the `out` or `Static/Application` parent that contains
 *   it).
 * - `normalizeModuleID`, `deriveLayer`, `normalizeLayer`, `normalizeHosts`,
 *   `moduleFilePath`, `toUpstreamTestPath`: shared canonicalisation helpers.
 *
 * ## Expected manifest fields
 *
 * ```json
 * {
 *   "schema": 1,
 *   "generator": "Rest Test::Stage",
 *   "roots": ["vs/base/test/common"],
 *   "harness": ["harness.html", "runner.js", "bridge.js", "assert.js"],
 *   "modules": [
 *     { "module": "vs/base/test/common/strings.test", "layer": "common", "kind": "test" }
 *   ]
 * }
 * ```
 *
 * Schema 1 is what Rest `Test::Stage::Manifest` emits today. Schema 2 is
 * reserved for the same document with additive fields; this reader accepts
 * both and also tolerates:
 *
 * - `id`, `moduleID`, `path`, `name` or `file` as the module id instead of
 *   `module`; string module entries are allowed.
 * - `hosts`, `eligibleHosts`, `hostEligibility`, `eligible`, `lanes` or `host`
 *   (string, array, or boolean map) for explicit host eligibility.
 * - `schema` as a number, numeric string, `v1`, or `land.test.manifest.v1`.
 * - `testModules` / `tests` as aliases for the `modules` array.
 * - `runtime: { available: boolean, reason?: string }` on a module entry
 *   (Rest `Test::Stage::Runtime` companion). It is preserved on the
 *   normalised module only when present, so manifests without it keep their
 *   existing shape.
 * - Additive build-time-import provenance: a module `provenance` object
 *   (`{ sourceSHA256, outputSHA256, map? }`) is preserved per module, and a
 *   top-level `build` object (`{ schema, program, artifact, certificate?,
 *   digest, configDigest, planDigest? }`)
 *   is preserved on the normalised manifest. Both are optional; older
 *   manifests keep their existing shape.
 *
 * An unknown future schema is refused rather than guessed at. A missing
 * schema is assumed to be 1 and recorded as a warning.
 *
 * ## Limits
 *
 * - Does not scan the compiled tree; only the manifest says what is a module.
 * - Does not validate that a compiled `.js` file exists (the lane does that so
 *   a missing module becomes a report entry, not a parse failure).
 */

import fs from "node:fs";
import path from "node:path";

/** The schema this toolkit writes into normalised manifests and reports. */
export const MANIFEST_SCHEMA_VERSION = 1;

/** Manifest schema numbers this reader understands. */
export const SUPPORTED_MANIFEST_SCHEMAS = Object.freeze([1, 2]);

/** The manifest path relative to the compiled `vs` directory. */
export const MANIFEST_RELATIVE_PATH = "land-test/manifest.json";

/** The upstream Node runner's test glob, relative to the compiled `out` root. */
export const UPSTREAM_NODE_TEST_GLOB = "**/test/**/*.test.js";

export class ManifestError extends Error {
	/**
	 * @param {string} message
	 * @param {string} [code]
	 */
	constructor(message, code = "ERR_LAND_TEST_MANIFEST") {
		super(message);
		this.name = "ManifestError";
		this.code = code;
	}
}

/**
 * Canonicalise a module id: forward slashes, no leading `./` or `/`, no
 * leading `src/`, no `.js` / `.ts` / `.d.ts` suffix. Keeps the `vs/` prefix
 * when present because Rest module ids include it.
 *
 * @param {unknown} raw
 * @returns {string}
 */
export function normalizeModuleID(raw) {
	if (typeof raw !== "string") {
		return "";
	}

	let id = raw
		.trim()
		.replace(/\\/g, "/")
		.replace(/^\.\//, "")
		.replace(/^\/+/, "");

	if (id.startsWith("src/")) {
		id = id.slice(4);
	}

	id = id.replace(/\.d\.ts$/, "").replace(/\.(?:js|ts)$/, "");
	id = id.replace(/\/+/g, "/");

	return id;
}

/**
 * The path of a module relative to the compiled `vs` directory, without the
 * `.js` suffix: `vs/base/test/common/strings.test` -> `base/test/common/strings.test`.
 *
 * @param {string} moduleID
 * @returns {string}
 */
export function moduleRelativePath(moduleID) {
	const id = normalizeModuleID(moduleID);

	return id.startsWith("vs/") ? id.slice(3) : id;
}

/**
 * The path of the compiled `.js` file for a module id, or `undefined` when the
 * id is empty or attempts to escape the `vs` directory.
 *
 * @param {string} vsDir
 * @param {string} moduleID
 * @returns {string | undefined}
 */
export function moduleFilePath(vsDir, moduleID) {
	const relative = moduleRelativePath(moduleID);

	if (!relative) {
		return undefined;
	}

	const segments = relative.split("/");

	if (
		segments.some(
			(segment) =>
				segment.length === 0 ||
				segment === "." ||
				segment === ".." ||
				segment.includes(":") ||
				segment.includes("\0"),
		)
	) {
		return undefined;
	}

	return path.join(vsDir, ...segments) + ".js";
}

/**
 * The upstream-style path used for exclusion matching, relative to the
 * compiled `out` root: `vs/base/test/common/strings.test.js`.
 *
 * @param {string} moduleID
 * @returns {string}
 */
export function toUpstreamTestPath(moduleID) {
	const id = normalizeModuleID(moduleID);

	return `${id.startsWith("vs/") ? id : `vs/${id}`}.js`;
}

/**
 * Mirror of Rest `Test::Stage::Layer::Fn`: the segment after the first `test`
 * segment of a module id, collapsed to `common`, `browser`, `node`, `electron`
 * or `unknown`.
 *
 * @param {string} moduleID
 * @returns {string}
 */
export function deriveLayer(moduleID) {
	const segments = normalizeModuleID(moduleID).split("/");
	const index = segments.indexOf("test");

	if (index < 0) {
		return "unknown";
	}

	const next = segments[index + 1] ?? "";

	if (next === "common") {
		return "common";
	}

	if (next === "browser") {
		return "browser";
	}

	if (next === "node") {
		return "node";
	}

	if (next.startsWith("electron")) {
		return "electron";
	}

	return "unknown";
}

/**
 * Normalise a manifest `layer` value. Known Rest layers are kept; common
 * aliases are mapped; an unrecognised layer is kept lower-cased so the
 * eligibility code can fall back to path rules.
 *
 * @param {unknown} value
 * @param {string} [moduleID]
 * @returns {string}
 */
export function normalizeLayer(value, moduleID = "") {
	if (typeof value === "string" && value.trim().length > 0) {
		const layer = value.trim().toLowerCase();

		if (
			layer === "nodejs" ||
			layer === "node.js" ||
			layer === "node-lane"
		) {
			return "node";
		}

		if (
			layer === "web" ||
			layer === "webview" ||
			layer === "workbench" ||
			layer === "workbench-iframe" ||
			layer === "renderer"
		) {
			return "browser";
		}

		if (layer.startsWith("electron")) {
			return "electron";
		}

		return layer;
	}

	return deriveLayer(moduleID);
}

/**
 * Normalise an explicit host-eligibility field to a lower-cased string array,
 * or `null` when the field is absent/unusable.
 *
 * @param {unknown} raw
 * @returns {string[] | null}
 */
export function normalizeHosts(raw) {
	if (raw === undefined || raw === null) {
		return null;
	}

	if (typeof raw === "string") {
		return raw.trim().length > 0 ? [raw.trim().toLowerCase()] : null;
	}

	if (Array.isArray(raw)) {
		return raw
			.filter(
				(entry) => typeof entry === "string" && entry.trim().length > 0,
			)
			.map((entry) => entry.trim().toLowerCase());
	}

	if (typeof raw === "object") {
		const falsy = new Set(["false", "no", "0", "off", "none"]);

		return Object.entries(raw)
			.filter(
				([, enabled]) =>
					enabled === true ||
					(typeof enabled === "string" &&
						enabled.trim().length > 0 &&
						!falsy.has(enabled.trim().toLowerCase())),
			)
			.map(([host]) => host.trim().toLowerCase());
	}

	return null;
}

/**
 * @param {unknown} value
 * @returns {number}
 */
function parseSchemaVersion(value) {
	if (typeof value === "number" && Number.isInteger(value)) {
		return value;
	}

	if (typeof value === "string") {
		const text = value.trim();
		const match =
			/^(\d+)$/.exec(text) ??
			/^v(\d+)$/i.exec(text) ??
			/^land\.test\.manifest(?:[.@/-]?v?)(\d+)$/i.exec(text);

		if (match) {
			return Number(match[1]);
		}
	}

	return Number.NaN;
}

/**
 * @param {unknown} value
 * @returns {string | null}
 */
function optionalString(value) {
	return typeof value === "string" && value.length > 0 ? value : null;
}

/**
 * @param {unknown} value
 * @returns {string[]}
 */
function optionalStringArray(value) {
	if (typeof value === "string") {
		return value.length > 0 ? [value] : [];
	}

	if (Array.isArray(value)) {
		return value.filter((entry) => typeof entry === "string");
	}

	return [];
}

/**
 * Parse manifest text into the normalised shape consumed by the lanes.
 *
 * @param {string} text
 * @param {{ source?: string }} [options]
 * @returns {{ schema: number, generator: string | null, roots: string[], harness: string[], modules: Array<{ module: string, layer: string, kind: string, hosts: string[] | null, runtime?: { available: boolean, reason?: string | null } }>, warnings: string[] }}
 */
export function parseManifest(text, { source = "<manifest>" } = {}) {
	let root;

	try {
		root = JSON.parse(text);
	} catch (error) {
		throw new ManifestError(
			`manifest parse ${source}: ${error instanceof Error ? error.message : String(error)}`,
		);
	}

	const warnings = [];

	if (Array.isArray(root)) {
		root = { modules: root };
		warnings.push("manifest is a bare module array; assuming schema 1");
	}

	if (!root || typeof root !== "object") {
		throw new ManifestError(`manifest ${source}: expected a JSON object`);
	}

	const rawSchema = root.schema ?? root.version ?? root.manifestVersion;
	let schema;

	if (rawSchema === undefined || rawSchema === null || rawSchema === "") {
		schema = 1;
		warnings.push("manifest has no schema; assuming schema 1");
	} else {
		schema = parseSchemaVersion(rawSchema);

		if (!Number.isInteger(schema)) {
			throw new ManifestError(
				`manifest ${source}: unrecognised schema ${JSON.stringify(rawSchema)}`,
			);
		}

		if (!SUPPORTED_MANIFEST_SCHEMAS.includes(schema)) {
			throw new ManifestError(
				`manifest ${source}: unsupported schema ${JSON.stringify(rawSchema)} (supported: ${SUPPORTED_MANIFEST_SCHEMAS.join(", ")})`,
			);
		}
	}

	const rawModules = root.modules ?? root.testModules ?? root.tests;

	if (!Array.isArray(rawModules)) {
		throw new ManifestError(`manifest ${source}: no modules array`);
	}

	/** @type {Array<{ module: string, layer: string, kind: string, hosts: string[] | null, runtime?: { available: boolean, reason?: string | null } }>} */
	const modules = [];
	/** @type {Set<string>} */
	const seen = new Set();

	for (let index = 0; index < rawModules.length; index++) {
		const rawEntry = rawModules[index];
		/** @type {Record<string, unknown>} */
		let entry;

		if (typeof rawEntry === "string") {
			entry = { module: rawEntry };
		} else if (
			rawEntry &&
			typeof rawEntry === "object" &&
			!Array.isArray(rawEntry)
		) {
			entry = rawEntry;
		} else {
			throw new ManifestError(
				`manifest ${source}: modules[${index}] is not an object or string`,
			);
		}

		const rawID =
			entry.module ??
			entry.id ??
			entry.moduleID ??
			entry.path ??
			entry.name ??
			entry.file ??
			entry.spec;
		const moduleID = normalizeModuleID(rawID);

		if (!moduleID) {
			throw new ManifestError(
				`manifest ${source}: modules[${index}] has no module id`,
			);
		}

		if (seen.has(moduleID)) {
			warnings.push(
				`duplicate module id ${moduleID}; keeping the first entry`,
			);
			continue;
		}

		seen.add(moduleID);

		const layer = normalizeLayer(entry.layer ?? entry.testLayer, moduleID);
		const rawKind = entry.kind ?? entry.testKind ?? entry.type ?? "test";
		const kind =
			typeof rawKind === "string" && rawKind.trim().length > 0
				? rawKind.trim().toLowerCase()
				: "test";
		const hosts = normalizeHosts(
			entry.hosts ??
				entry.eligibleHosts ??
				entry.hostEligibility ??
				entry.eligible ??
				entry.lanes ??
				entry.host,
		);

		/** @type {{ available: boolean, reason?: string | null } | undefined} */
		let runtime;

		if (
			entry.runtime &&
			typeof entry.runtime === "object" &&
			!Array.isArray(entry.runtime)
		) {
			const rawRuntime =
				/** @type {{ available?: unknown, reason?: unknown }} */ (
					entry.runtime
				);
			const available = rawRuntime.available !== false;

			runtime = { available };

			if (!available || typeof rawRuntime.reason === "string") {
				runtime.reason = optionalString(rawRuntime.reason);
			}
		}

		/** @type {{ hosts: string[] | null, kind: string, layer: string, module: string, runtime?: { available: boolean, reason?: string | null } }} */
		const normalised = { hosts, kind, layer, module: moduleID };

		if (runtime) {
			normalised.runtime = runtime;
		}

		if (
			entry.provenance &&
			typeof entry.provenance === "object" &&
			!Array.isArray(entry.provenance)
		) {
			normalised.provenance = entry.provenance;
		}

		modules.push(normalised);
	}

	const normalisedManifest = {
		generator: optionalString(root.generator),
		harness: optionalStringArray(root.harness),
		modules,
		roots: optionalStringArray(root.roots),
		schema,
		warnings,
	};

	if (
		root.build &&
		typeof root.build === "object" &&
		!Array.isArray(root.build)
	) {
		normalisedManifest.build = root.build;
	}

	return normalisedManifest;
}

/**
 * Read and parse a manifest file.
 *
 * @param {string} manifestPath
 * @returns {ReturnType<typeof parseManifest>}
 */
export function loadManifest(manifestPath) {
	let text;

	try {
		text = fs.readFileSync(manifestPath, "utf8");
	} catch (error) {
		throw new ManifestError(
			`manifest read ${manifestPath}: ${error instanceof Error ? error.message : String(error)}`,
			"ERR_LAND_TEST_MANIFEST_MISSING",
		);
	}

	return parseManifest(text, { source: manifestPath });
}

/**
 * Resolve `--out` to the compiled `vs` directory and its manifest.
 *
 * Accepted `--out` values:
 * - `<compiled out>/vs` or `<package>/Static/Application/vs`
 * - `<compiled out>` or `<package>/Static/Application` (the parent containing `vs`)
 * - `<compiled out>/vs/land-test` (the directory holding `manifest.json`)
 *
 * @param {string} out
 * @param {string} [cwd]
 * @returns {{ outDir: string, outRoot: string, manifestPath: string }}
 */
export function resolveOut(out, cwd = process.cwd()) {
	if (typeof out !== "string" || out.trim().length === 0) {
		throw new ManifestError(
			"--out is required (the compiled out/vs or package Static/Application/vs directory)",
		);
	}

	const absolute = path.resolve(cwd, out);
	const candidates = [];

	if (path.basename(absolute).toLowerCase() === "land-test") {
		candidates.push({
			manifestPath: path.join(absolute, "manifest.json"),
			outDir: path.dirname(absolute),
		});
	}

	candidates.push(
		{
			manifestPath: path.join(absolute, MANIFEST_RELATIVE_PATH),
			outDir: absolute,
		},
		{
			manifestPath: path.join(absolute, "vs", MANIFEST_RELATIVE_PATH),
			outDir: path.join(absolute, "vs"),
		},
	);

	for (const candidate of candidates) {
		if (fs.existsSync(candidate.manifestPath)) {
			return {
				manifestPath: candidate.manifestPath,
				outDir: candidate.outDir,
				outRoot:
					path.basename(candidate.outDir).toLowerCase() === "vs"
						? path.dirname(candidate.outDir)
						: candidate.outDir,
			};
		}
	}

	throw new ManifestError(
		`test manifest not found: looked for ${candidates.map((candidate) => candidate.manifestPath).join(" and ")} (stage with LandTestMode=1, or pass the compiled out/vs or Static/Application/vs directory)`,
		"ERR_LAND_TEST_MANIFEST_MISSING",
	);
}

/**
 * The package identity recorded in a report: `name` and `version` from the
 * nearest Land-owned `package.json` around the compiled `vs` directory
 * (fixtures and Land packages), skipping the upstream VS Code package that
 * Rest copies beside the compiled tree; falls back to the Land repository
 * package, or to the upstream identity when no Land package exists.
 *
 * @param {string} outDir
 * @param {string} repoRoot
 * @returns {{ name: string, version: string } | null}
 */
export function packageIdentityFor(outDir, repoRoot) {
	const candidates = [
		path.join(path.dirname(outDir), "package.json"),
		path.join(outDir, "package.json"),
		path.join(path.dirname(path.dirname(outDir)), "package.json"),
		path.join(repoRoot, "package.json"),
	];
	const upstreamNames = new Set([
		"code-oss-dev",
		"code-oss",
		"visual-studio-code",
		"vscode",
	]);
	let fallback = null;

	for (const candidate of candidates) {
		try {
			const parsed = JSON.parse(fs.readFileSync(candidate, "utf8"));

			if (typeof parsed.name === "string" && parsed.name.length > 0) {
				const identity = {
					name: parsed.name,
					version:
						typeof parsed.version === "string"
							? parsed.version
							: null,
				};

				if (!upstreamNames.has(parsed.name.toLowerCase())) {
					return identity;
				}

				fallback ??= identity;
			}
		} catch {
			// try the next candidate
		}
	}

	return fallback;
}
