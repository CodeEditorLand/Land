/**
 * # Script/Test/lib/applicability.mjs: declarative post-run applicability overlay
 *
 * ## Contract
 *
 * - `land.json` (`Element/Rest/Test/Upstream/Applicability/land.json`, schema
 *   `land.test.applicability.v1`) is the declarative list of upstream Node test
 *   cases that are intentionally inapplicable in Land. Each rule names one
 *   report module, a class, a precise reason, the evidence behind it, optional
 *   conditions (`requires`), and the exact failing test titles and/or title
 *   regexes it covers.
 * - `applyApplicability(modules, context) -> { modules, totalsPatch, matched, warnings }`
 *   is a pure post-run classifier over `land.test.report.v1` module records. It
 *   never edits tests or product code and never changes a test's outcome: it
 *   only removes the *named failed tests* from `failures` and `failed`, records
 *   them in `notApplicableFailures` / `notApplicableTests`, and recomputes the
 *   module state:
 *     - remaining failures -> `failed` (all other failures stay untouched);
 *     - no remaining failures and `passed > 0` -> `passed` (passes preserved);
 *     - no remaining failures, `passed === 0`, `pending > 0` -> `pending`;
 *     - only matched failures -> `not_applicable` with a mandatory `reason`.
 *   Only `failure.type === "test"` entries of a module whose state is `failed`
 *   are eligible, so load/hook/timeout/missing/empty failures are never masked.
 *   Passing tests are never touched, so pure-helper passes in a substituted
 *   module stay counted. Unknown failures are never matched and stay failures.
 * - Conditions are evaluated from `context` and are injectable:
 *     - `context.brandProfile` (default `env.LAND_BRAND_PROFILE` or
 *       `"land-branded"`);
 *     - `context.variant` (default `env.LAND_VARIANT` or `null`);
 *     - `context.capabilities`: `{ [name]: boolean | (context) => boolean }`.
 *       Built-in detectors default to filesystem/env checks:
 *       `devContainerCli` (bundled `@devcontainers/cli/devcontainer.js` exists
 *       with package version `0.91.0`) and `fixtureDigest` (SHA-256 of the
 *       fixture path, defaulting to the staged out tree or upstream src).
 *     - `context.fixturePath`, `context.outDir`, `context.repoRoot`,
 *       `context.nodeModulesDir`, `context.env` steer the default detectors.
 * - A rule whose condition is not met is inactive: it matches nothing and
 *   emits no warning. An active rule that declares a title/regex which matches
 *   no failed test in a module that *is* present emits a warning and masks
 *   nothing; a rule for a module absent from a partial run is simply skipped.
 * - `totalsPatch` holds absolute values for every report total that changes
 *   after classification, plus `notApplicableTests` (always present, `0` when
 *   nothing matched). `mergeTotalsPatch(totals, totalsPatch)` applies it.
 * - `validateApplicabilityProfile(profile, modules)` checks every declared
 *   title/regex against a report so a typo cannot silently fail; it is the
 *   static companion to the runtime `warnings`.
 * - `summarizeApplicabilityProfile(profile)` reports exact rule counts per
 *   module (`rules`, `ruleIDs`, `classes`, `exactTitles`, `titlePatterns`)
 *   for auditing.
 * - `applicabilityProfileDigest(profilePath)` returns the SHA-256 of the
 *   profile bytes so a report can record which overlay revision classified it.
 * - A matched rule that requires a fixture digest records the *observed*
 *   digest in the annotated failure/matched entry evidence
 *   (`...; observed fixture sha256: <digest>`), so the evidence names the
 *   actual bytes that satisfied the condition, not only the declared pin.
 *
 * ## Integration (node-lane)
 *
 * 1. Run modules and `assemble()` the report as today; keep the existing
 *    unexpected-error reconciliation before classification.
 * 2. `const overlay = applyApplicability(report.modules, { variant, repoRoot, outDir: report.target?.out });`
 * 3. `report.modules = overlay.modules;`
 * 4. `report.warnings.push(...overlay.warnings);`
 * 5. `finalizeReport(report);` (recomputes `totals` and `ok` from the
 *    classified modules, so a module with remaining passes is `passed` and a
 *    module with only matched skips is `not_applicable`).
 * 6. `report.totals = mergeTotalsPatch(report.totals, overlay.totalsPatch);`
 *    to add `notApplicableTests` and keep the patched counters absolute.
 *
 * ## Limits
 *
 * - The overlay is post-run only. It cannot prevent a matched test from
 *   executing, timing out, or logging; it classifies its recorded failure.
 * - It does not read the report file or compute `ok`; `report.mjs` owns totals
 *   and finalization. It does not mutate the input modules or rules.
 * - `devContainerCli` checks the bundled CLI's package version (`0.91.0`), not
 *   a live `--version` spawn; `docker` daemon availability is not modelled
 *   because no listed rule needs it.
 */

import crypto from "node:crypto";
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

import { computeTotals } from "./report.mjs";

/** Schema id of the owner-local applicability profile (`Element/Rest/Test/Upstream/Applicability/*.json`). */
export const APPLICABILITY_SCHEMA = "land.test.applicability.v1";

/** Allowed `class` values for a rule. */
export const APPLICABILITY_CLASSES = Object.freeze([
	"intentional-variant",
	"intentional-branding",
	"environment-prerequisite",
	"known-upstream-defect",
]);

/** Brand profile assumed when `context.brandProfile` / `LAND_BRAND_PROFILE` is absent. */
export const DEFAULT_BRAND_PROFILE = "land-branded";

/** Bundled `@devcontainers/cli` version the upstream test asserts. */
export const DEV_CONTAINER_CLI_VERSION = "0.91.0";

const PROFILE_FILE = fileURLToPath(
	new URL(
		"../../../Element/Rest/Test/Upstream/Applicability/land.json",
		import.meta.url,
	),
);

const REQUIRES_KEYS = new Set([
	"brandProfile",
	"variant",
	"capabilities",
	"fixture",
]);

/**
 * Absolute path of the bundled Land applicability profile.
 *
 * @returns {string}
 */
export function applicabilityProfilePath() {
	return PROFILE_FILE;
}

/**
 * SHA-256 of the applicability profile file, or `null` when it is unreadable.
 *
 * @param {string} [profilePath]
 * @returns {string | null}
 */
export function applicabilityProfileDigest(profilePath = PROFILE_FILE) {
	try {
		return crypto
			.createHash("sha256")
			.update(fs.readFileSync(profilePath))
			.digest("hex");
	} catch {
		return null;
	}
}

/**
 * @param {unknown} value
 * @param {string} what
 * @param {string} label
 * @returns {string[]}
 */
function stringList(value, what, label) {
	if (typeof value === "string" && value.length > 0) {
		return [value];
	}

	if (
		Array.isArray(value) &&
		value.length > 0 &&
		value.every((item) => typeof item === "string" && item.length > 0)
	) {
		return [...value];
	}

	throw new Error(
		`applicability rule ${label}: ${what} must be a non-empty string or non-empty string array`,
	);
}

/**
 * Validate and normalize a rule's `requires` block. Unknown keys are rejected
 * so a typo cannot silently activate a rule.
 *
 * @param {unknown} requires
 * @param {string} label
 */
function normalizeRequires(requires, label) {
	if (requires === undefined || requires === null) {
		return Object.freeze({});
	}

	if (typeof requires !== "object" || Array.isArray(requires)) {
		throw new Error(
			`applicability rule ${label}: requires must be an object`,
		);
	}

	for (const key of Object.keys(requires)) {
		if (!REQUIRES_KEYS.has(key)) {
			throw new Error(
				`applicability rule ${label}: unknown requires key ${JSON.stringify(key)} (allowed: ${[...REQUIRES_KEYS].join(", ")})`,
			);
		}
	}

	/** @type {Record<string, unknown>} */
	const normalized = {};

	if (requires.brandProfile !== undefined) {
		normalized.brandProfile = Object.freeze(
			stringList(requires.brandProfile, "requires.brandProfile", label),
		);
	}

	if (requires.variant !== undefined) {
		normalized.variant = Object.freeze(
			stringList(requires.variant, "requires.variant", label),
		);
	}

	if (requires.capabilities !== undefined) {
		if (
			!requires.capabilities ||
			typeof requires.capabilities !== "object" ||
			Array.isArray(requires.capabilities)
		) {
			throw new Error(
				`applicability rule ${label}: requires.capabilities must be an object mapping capability names to booleans`,
			);
		}

		/** @type {Record<string, boolean>} */
		const capabilities = {};

		for (const [name, expected] of Object.entries(requires.capabilities)) {
			if (typeof expected !== "boolean") {
				throw new Error(
					`applicability rule ${label}: requires.capabilities.${name} must be a boolean`,
				);
			}

			capabilities[name] = expected;
		}

		normalized.capabilities = Object.freeze(capabilities);
	}

	if (requires.fixture !== undefined) {
		const fixture = requires.fixture;

		if (!fixture || typeof fixture !== "object" || Array.isArray(fixture)) {
			throw new Error(
				`applicability rule ${label}: requires.fixture must be { path, sha256 }`,
			);
		}

		if (typeof fixture.path !== "string" || fixture.path.length === 0) {
			throw new Error(
				`applicability rule ${label}: requires.fixture.path must be a non-empty string`,
			);
		}

		if (
			typeof fixture.sha256 !== "string" ||
			!/^[0-9a-fA-F]{64}$/.test(fixture.sha256)
		) {
			throw new Error(
				`applicability rule ${label}: requires.fixture.sha256 must be a 64-character hex SHA-256`,
			);
		}

		normalized.fixture = Object.freeze({
			path: fixture.path,
			sha256: fixture.sha256.toLowerCase(),
		});
	}

	return Object.freeze(normalized);
}

/**
 * @param {unknown} rule
 * @param {number} index
 */
function normalizeRule(rule, index) {
	if (!rule || typeof rule !== "object" || Array.isArray(rule)) {
		throw new Error(
			`applicability rule at index ${index} must be an object`,
		);
	}

	const moduleID = rule.module;

	if (typeof moduleID !== "string" || moduleID.length === 0) {
		throw new Error(
			`applicability rule at index ${index}: module must be a non-empty string`,
		);
	}

	const id =
		typeof rule.id === "string" && rule.id.length > 0
			? rule.id
			: `${moduleID}#${index}`;
	const label = JSON.stringify(id);

	if (!APPLICABILITY_CLASSES.includes(rule.class)) {
		throw new Error(
			`applicability rule ${label}: class must be one of ${APPLICABILITY_CLASSES.join(", ")}`,
		);
	}

	if (typeof rule.reason !== "string" || rule.reason.trim().length === 0) {
		throw new Error(
			`applicability rule ${label}: reason must be a non-empty string`,
		);
	}

	if (
		typeof rule.evidence !== "string" ||
		rule.evidence.trim().length === 0
	) {
		throw new Error(
			`applicability rule ${label}: evidence must be a non-empty string`,
		);
	}

	/** @type {string[]} */
	const titles = [];
	/** @type {string[]} */
	const patternSources = [];

	const addTitle = (title) => {
		if (typeof title !== "string" || title.length === 0) {
			throw new Error(
				`applicability rule ${label}: every declared title must be a non-empty string`,
			);
		}

		if (titles.includes(title)) {
			throw new Error(
				`applicability rule ${label}: duplicate title ${JSON.stringify(title)}`,
			);
		}

		titles.push(title);
	};

	const addPattern = (source) => {
		if (typeof source !== "string" || source.length === 0) {
			throw new Error(
				`applicability rule ${label}: every title pattern must be a non-empty regex source`,
			);
		}

		if (patternSources.includes(source)) {
			throw new Error(
				`applicability rule ${label}: duplicate title pattern ${JSON.stringify(source)}`,
			);
		}

		patternSources.push(source);
	};

	if (rule.title !== undefined) {
		addTitle(rule.title);
	}

	if (rule.titles !== undefined) {
		if (!Array.isArray(rule.titles)) {
			throw new Error(
				`applicability rule ${label}: titles must be an array of exact test titles`,
			);
		}

		for (const title of rule.titles) {
			addTitle(title);
		}
	}

	if (rule.titleRegex !== undefined) {
		addPattern(rule.titleRegex);
	}

	if (rule.titlePatterns !== undefined) {
		if (!Array.isArray(rule.titlePatterns)) {
			throw new Error(
				`applicability rule ${label}: titlePatterns must be an array of regex sources`,
			);
		}

		for (const source of rule.titlePatterns) {
			addPattern(source);
		}
	}

	if (titles.length === 0 && patternSources.length === 0) {
		throw new Error(
			`applicability rule ${label}: declares no title/titles/titleRegex/titlePatterns`,
		);
	}

	const patterns = patternSources.map((source) => {
		try {
			return Object.freeze({ regex: new RegExp(source), source });
		} catch (error) {
			throw new Error(
				`applicability rule ${label}: invalid title pattern ${JSON.stringify(source)}: ${error instanceof Error ? error.message : String(error)}`,
			);
		}
	});

	return Object.freeze({
		class: rule.class,
		evidence: rule.evidence,
		id,
		module: moduleID,
		patterns: Object.freeze(patterns),
		reason: rule.reason,
		requires: normalizeRequires(rule.requires, label),
		titles: Object.freeze(titles),
	});
}

/**
 * Normalize a profile object, a rules array, or `{ rules: [...] }` into
 * validated, frozen rules. Throws on structural errors (unknown condition
 * keys, invalid regex, missing reason/evidence, duplicate rule ids).
 *
 * @param {unknown} input
 * @returns {ReadonlyArray<ReturnType<typeof normalizeRule>>}
 */
export function normalizeApplicabilityRules(input) {
	/** @type {unknown[]} */
	let rawRules;

	if (Array.isArray(input)) {
		rawRules = input;
	} else if (
		input &&
		typeof input === "object" &&
		Array.isArray(input.rules)
	) {
		rawRules = input.rules;
	} else {
		throw new Error(
			"applicability profile must be a rules array or an object with a rules array",
		);
	}

	const rules = rawRules.map((rule, index) => normalizeRule(rule, index));
	const ids = new Set();

	for (const rule of rules) {
		if (ids.has(rule.id)) {
			throw new Error(
				`applicability profile has duplicate rule id ${JSON.stringify(rule.id)}`,
			);
		}

		ids.add(rule.id);
	}

	return Object.freeze(rules);
}

/**
 * Read and structurally validate a profile JSON file.
 *
 * @param {string} [profilePath]
 * @returns {Record<string, any>}
 */
export function loadApplicabilityProfile(profilePath = PROFILE_FILE) {
	/** @type {string} */
	let text;

	try {
		text = fs.readFileSync(profilePath, "utf8");
	} catch (error) {
		throw new Error(
			`cannot read applicability profile ${profilePath}: ${error instanceof Error ? error.message : String(error)}`,
		);
	}

	/** @type {unknown} */
	let parsed;

	try {
		parsed = JSON.parse(text);
	} catch (error) {
		throw new Error(
			`applicability profile ${profilePath} is not valid JSON: ${error instanceof Error ? error.message : String(error)}`,
		);
	}

	if (!parsed || typeof parsed !== "object" || Array.isArray(parsed)) {
		throw new Error(
			`applicability profile ${profilePath} must be a JSON object`,
		);
	}

	if (parsed.schema !== APPLICABILITY_SCHEMA) {
		throw new Error(
			`applicability profile ${profilePath} has schema ${JSON.stringify(parsed.schema)}; expected ${JSON.stringify(APPLICABILITY_SCHEMA)}`,
		);
	}

	normalizeApplicabilityRules(parsed);

	return parsed;
}

/**
 * Locate the bundled `@devcontainers/cli` package and report its version as
 * evidence for the `devContainerCli` capability. Only the package's existence
 * and `package.json` version (`0.91.0`) are checked; the CLI is not spawned.
 *
 * @param {Record<string, any>} [context]
 * @returns {{ available: boolean, expectedVersion: string, path: string | null, version: string | null, searched: string[] }}
 */
export function probeDevContainerCLI(context = {}) {
	const env = context.env ?? process.env;
	/** @type {string[]} */
	const dirs = [];
	const pushDir = (dir) => {
		if (typeof dir !== "string" || dir.length === 0) {
			return;
		}

		const resolved = path.resolve(dir);

		if (!dirs.includes(resolved)) {
			dirs.push(resolved);
		}
	};

	pushDir(context.nodeModulesDir);
	pushDir(env.VSCODE_DEV_INJECT_NODE_MODULE_LOOKUP_PATH);

	if (typeof context.outDir === "string" && context.outDir.length > 0) {
		const outDir = path.resolve(context.outDir);
		// `out/vs` -> staged package root `<Target>/node_modules`, `out/node_modules`,
		// and the merged test-runtime packages.
		pushDir(path.resolve(outDir, "..", "..", "node_modules"));
		pushDir(path.resolve(outDir, "..", "node_modules"));
		pushDir(
			path.resolve(outDir, "..", "..", "test-runtime", "node_modules"),
		);
	}

	if (typeof context.repoRoot === "string" && context.repoRoot.length > 0) {
		const root = path.resolve(context.repoRoot);
		pushDir(path.join(root, "node_modules"));
		pushDir(path.join(root, "Element", "Rest", "node_modules"));
		pushDir(
			path.join(
				root,
				"Target",
				"tmp",
				"rest-isolated",
				"Element",
				"Rest",
				"node_modules",
			),
		);
		pushDir(
			path.join(
				root,
				"Target",
				"tmp",
				"rest-isolated",
				"Element",
				"Rest",
				"Target",
				"Microsoft",
				"VSCode",
				"node_modules",
			),
		);
		pushDir(
			path.join(
				root,
				"Target",
				"tmp",
				"rest-isolated",
				"Element",
				"Rest",
				"Target",
				"Microsoft",
				"VSCode",
				"test-runtime",
				"node_modules",
			),
		);
	}

	/** @type {string[]} */
	const searched = [];
	/** @type {{ path: string, version: string | null } | null} */
	let found = null;

	for (const dir of dirs) {
		const cliPath = path.join(
			dir,
			"@devcontainers",
			"cli",
			"devcontainer.js",
		);

		searched.push(cliPath);

		if (!fs.existsSync(cliPath)) {
			continue;
		}

		/** @type {string | null} */
		let version = null;

		try {
			const pkg = JSON.parse(
				fs.readFileSync(
					path.join(dir, "@devcontainers", "cli", "package.json"),
					"utf8",
				),
			);

			version = typeof pkg.version === "string" ? pkg.version : null;
		} catch {
			// Missing or unreadable package.json: keep version null.
		}

		if (!found) {
			found = { path: cliPath, version };
		}

		if (version === DEV_CONTAINER_CLI_VERSION) {
			return {
				available: true,
				expectedVersion: DEV_CONTAINER_CLI_VERSION,
				path: cliPath,
				searched,
				version,
			};
		}
	}

	return {
		available: false,
		expectedVersion: DEV_CONTAINER_CLI_VERSION,
		path: found?.path ?? null,
		searched,
		version: found?.version ?? null,
	};
}

/**
 * SHA-256 of a fixture file, looked up relative to the staged out tree and the
 * upstream source tree. Returns `null` when no candidate exists.
 *
 * @param {string} fixturePath
 * @param {Record<string, any>} [context]
 * @returns {string | null}
 */
export function defaultFixtureDigest(fixturePath, context = {}) {
	const relative = String(fixturePath).replace(/\\/g, "/");
	const stripped = relative.replace(/^vs\//, "");
	/** @type {string[]} */
	const candidates = [];
	const push = (candidate) => {
		if (typeof candidate !== "string" || candidate.length === 0) {
			return;
		}

		const resolved = path.resolve(candidate);

		if (!candidates.includes(resolved)) {
			candidates.push(resolved);
		}
	};

	if (
		typeof context.fixturePath === "string" &&
		context.fixturePath.length > 0
	) {
		push(context.fixturePath);
	}

	if (typeof context.outDir === "string" && context.outDir.length > 0) {
		const out = path.resolve(context.outDir);
		push(path.join(out, stripped));
		push(path.join(out, relative));
	}

	/** @type {string[]} */
	const roots = [];

	if (typeof context.repoRoot === "string" && context.repoRoot.length > 0) {
		roots.push(path.resolve(context.repoRoot));
	}

	roots.push(process.cwd());

	for (const root of roots) {
		push(
			path.join(
				root,
				"Dependency",
				"Microsoft",
				"Dependency",
				"Editor",
				"src",
				relative,
			),
		);
		push(
			path.join(
				root,
				"Target",
				"tmp",
				"rest-isolated",
				"Element",
				"Rest",
				"Target",
				"Microsoft",
				"VSCode",
				"out",
				stripped,
			),
		);
	}

	for (const candidate of candidates) {
		try {
			if (fs.statSync(candidate).isFile()) {
				return crypto
					.createHash("sha256")
					.update(fs.readFileSync(candidate))
					.digest("hex");
			}
		} catch {
			// Try the next candidate.
		}
	}

	return null;
}

/**
 * @param {Record<string, any>} context
 */
function resolveContext(context) {
	const env = context.env ?? process.env;

	return {
		brandProfile:
			context.brandProfile ??
			env.LAND_BRAND_PROFILE ??
			DEFAULT_BRAND_PROFILE,
		capabilities: context.capabilities ?? {},
		env,
		fixturePath: context.fixturePath ?? null,
		nodeModulesDir: context.nodeModulesDir ?? null,
		outDir: context.outDir ?? null,
		repoRoot: context.repoRoot ?? null,
		variant: context.variant ?? env.LAND_VARIANT ?? null,
	};
}

/**
 * Resolve a named capability. Injected values win; `devContainerCli` defaults
 * to the filesystem probe. Unknown names are unavailable (`undefined`).
 *
 * @param {string} name
 * @param {Record<string, any>} context
 * @returns {boolean | undefined}
 */
function capabilityValue(name, context) {
	const capabilities = context.capabilities;

	if (capabilities && Object.hasOwn(capabilities, name)) {
		const value = capabilities[name];

		if (typeof value === "function") {
			return Boolean(value(context));
		}

		return Boolean(value);
	}

	if (name === "devContainerCli") {
		return probeDevContainerCLI(context).available;
	}

	return undefined;
}

/**
 * @param {{ path: string, sha256: string }} fixture
 * @param {Record<string, any>} context
 * @returns {string | null}
 */
function resolveFixtureDigest(fixture, context) {
	const capabilities = context.capabilities;

	if (capabilities && Object.hasOwn(capabilities, "fixtureDigest")) {
		const injected = capabilities.fixtureDigest;

		if (typeof injected === "function") {
			const value = injected(fixture.path, context);

			return typeof value === "string" ? value.toLowerCase() : null;
		}

		return typeof injected === "string" ? injected.toLowerCase() : null;
	}

	return defaultFixtureDigest(fixture.path, context);
}

/**
 * @param {Readonly<Record<string, any>>} requires
 * @param {Record<string, any>} context
 * @returns {boolean}
 */
function requiresMet(requires, context) {
	if (
		requires.brandProfile &&
		!requires.brandProfile.includes(context.brandProfile)
	) {
		return false;
	}

	if (requires.variant) {
		if (
			context.variant === null ||
			context.variant === undefined ||
			!requires.variant.includes(context.variant)
		) {
			return false;
		}
	}

	if (requires.capabilities) {
		for (const [name, expected] of Object.entries(requires.capabilities)) {
			const actual = capabilityValue(name, context) === true;

			if (actual !== expected) {
				return false;
			}
		}
	}

	if (requires.fixture) {
		const digest = resolveFixtureDigest(requires.fixture, context);

		if (digest !== requires.fixture.sha256) {
			return false;
		}
	}

	return true;
}

/**
 * Post-run classification of report modules against the applicability profile.
 *
 * @param {Array<Record<string, any>>} modules `report.modules` records.
 * @param {{
 *   profile?: Record<string, any> | Array<Record<string, any>>,
 *   rules?: Array<Record<string, any>>,
 *   profilePath?: string,
 *   variant?: string | null,
 *   brandProfile?: string,
 *   capabilities?: Record<string, boolean | ((context: any) => boolean) | string | null>,
 *   env?: Record<string, string | undefined>,
 *   repoRoot?: string,
 *   outDir?: string,
 *   nodeModulesDir?: string,
 *   fixturePath?: string,
 * }} [context]
 * @returns {{
 *   modules: Array<Record<string, any>>,
 *   totalsPatch: Record<string, number>,
 *   matched: Array<{ module: string, title: string, ruleID: string, class: string, reason: string, evidence: string, message?: string }>,
 *   warnings: string[],
 * }}
 */
export function applyApplicability(modules, context = {}) {
	if (!Array.isArray(modules)) {
		throw new TypeError(
			"applyApplicability expects the report's modules array",
		);
	}

	const resolved = resolveContext(context);
	const profile =
		context.profile ??
		context.rules ??
		loadApplicabilityProfile(
			typeof context.profilePath === "string"
				? context.profilePath
				: PROFILE_FILE,
		);
	const rules = normalizeApplicabilityRules(profile);
	const activeRules = rules.filter((rule) =>
		requiresMet(rule.requires, resolved),
	);
	/** @type {Map<string, string>} */
	const evidenceByRule = new Map();

	for (const rule of activeRules) {
		let evidence = rule.evidence;

		if (rule.requires.fixture) {
			const digest = resolveFixtureDigest(
				rule.requires.fixture,
				resolved,
			);

			if (typeof digest === "string" && digest.length > 0) {
				evidence = `${rule.evidence}; observed fixture sha256: ${digest}`;
			}
		}

		evidenceByRule.set(rule.id, evidence);
	}

	/** @type {Map<string, ReturnType<typeof normalizeRule>[]>} */
	const activeByModule = new Map();

	for (const rule of activeRules) {
		const list = activeByModule.get(rule.module) ?? [];

		list.push(rule);
		activeByModule.set(rule.module, list);
	}

	/** @type {Array<Map<number, { rule: ReturnType<typeof normalizeRule> }>>} */
	const classifications = new Array(modules.length);
	/** @type {string[]} */
	const warnings = [];
	/** @type {Map<string, { exactMatched: Set<string>, patternMatched: Set<string> }>} */
	const ruleStats = new Map();

	for (const rule of activeRules) {
		ruleStats.set(rule.id, {
			exactMatched: new Set(),
			patternMatched: new Set(),
		});
	}

	for (let moduleIndex = 0; moduleIndex < modules.length; moduleIndex++) {
		const record = modules[moduleIndex];

		if (!record || typeof record.module !== "string") {
			continue;
		}

		const rulesForModule = activeByModule.get(record.module);

		if (!rulesForModule || rulesForModule.length === 0) {
			continue;
		}

		const failures = Array.isArray(record.failures) ? record.failures : [];
		/** @type {Map<number, { rule: ReturnType<typeof normalizeRule> }>} */
		const perFailure = new Map();

		if (record.state === "failed") {
			for (
				let failureIndex = 0;
				failureIndex < failures.length;
				failureIndex++
			) {
				const failure = failures[failureIndex];

				// Only recorded failed *tests* are eligible; load/hook/timeout/
				// missing/empty failures and every passing test are never touched.
				if (
					!failure ||
					failure.type !== "test" ||
					typeof failure.title !== "string"
				) {
					continue;
				}

				/** @type {Array<{ rule: ReturnType<typeof normalizeRule>, exact: boolean, patternSource: string | null }>} */
				const hits = [];

				for (const rule of rulesForModule) {
					const exact = rule.titles.includes(failure.title);
					/** @type {string | null} */
					let patternSource = null;

					for (const pattern of rule.patterns) {
						if (pattern.regex.test(failure.title)) {
							patternSource = pattern.source;
							break;
						}
					}

					if (exact || patternSource !== null) {
						hits.push({ exact, patternSource, rule });
					}
				}

				if (hits.length === 0) {
					continue;
				}

				const chosen = hits[0];

				perFailure.set(failureIndex, { rule: chosen.rule });

				const stats = ruleStats.get(chosen.rule.id);

				if (chosen.exact) {
					stats?.exactMatched.add(failure.title);
				}

				if (chosen.patternSource !== null) {
					stats?.patternMatched.add(chosen.patternSource);
				}

				if (hits.length > 1) {
					warnings.push(
						`applicability: failed test ${JSON.stringify(failure.title)} in ${record.module} matched multiple active rules (${hits.map((hit) => JSON.stringify(hit.rule.id)).join(", ")}); applied ${JSON.stringify(chosen.rule.id)}`,
					);
				}
			}
		}

		// Unmatched declarations in a module that is part of this run are inert
		// and reported, never silently treated as matches.
		for (const rule of rulesForModule) {
			const stats = ruleStats.get(rule.id);
			/** @type {string[]} */
			const missing = [];

			for (const title of rule.titles) {
				if (!stats?.exactMatched.has(title)) {
					missing.push(JSON.stringify(title));
				}
			}

			for (const pattern of rule.patterns) {
				if (!stats?.patternMatched.has(pattern.source)) {
					missing.push(`/${pattern.source}/`);
				}
			}

			if (missing.length > 0) {
				const declared = rule.titles.length + rule.patterns.length;
				const examples = missing.slice(0, 3).join(", ");
				const stateNote =
					record.state === "failed"
						? ""
						: ` (module state is ${JSON.stringify(record.state)}, not "failed")`;

				warnings.push(
					`applicability rule ${JSON.stringify(rule.id)} (${rule.module}): ${missing.length} of ${declared} declared title(s)/pattern(s) matched no failed test${stateNote}: ${examples}${missing.length > 3 ? ", ..." : ""}; unmatched entries are inert and mask nothing`,
				);
			}
		}

		if (perFailure.size > 0) {
			classifications[moduleIndex] = perFailure;
		}
	}

	let totalMatched = 0;
	/** @type {Array<{ module: string, title: string, ruleID: string, class: string, reason: string, evidence: string, message?: string }>} */
	const matched = [];

	const classifiedModules = modules.map((record, moduleIndex) => {
		const perFailure = classifications[moduleIndex];

		if (!perFailure || perFailure.size === 0 || !record) {
			return record;
		}

		const originalFailures = Array.isArray(record.failures)
			? record.failures
			: [];
		/** @type {Array<Record<string, any>>} */
		const remainingFailures = [];
		/** @type {Array<Record<string, any>>} */
		const skippedFailures = [];

		for (
			let failureIndex = 0;
			failureIndex < originalFailures.length;
			failureIndex++
		) {
			const failure = originalFailures[failureIndex];
			const hit = perFailure.get(failureIndex);

			if (!hit) {
				remainingFailures.push(failure);
				continue;
			}

			const rule = hit.rule;
			const evidence = evidenceByRule.get(rule.id) ?? rule.evidence;
			const annotated = {
				...failure,
				applicability: "not_applicable",
				ruleID: rule.id,
				class: rule.class,
				reason: rule.reason,
				evidence,
			};

			skippedFailures.push(annotated);
			totalMatched += 1;

			/** @type {{ module: string, title: string, ruleID: string, class: string, reason: string, evidence: string, message?: string }} */
			const entry = {
				class: rule.class,
				evidence,
				module: record.module,
				reason: rule.reason,
				ruleID: rule.id,
				title: failure.title,
			};

			if (typeof failure.message === "string") {
				entry.message = failure.message;
			}

			matched.push(entry);
		}

		const skippedCount = skippedFailures.length;
		const originalFailed =
			typeof record.failed === "number" && Number.isFinite(record.failed)
				? record.failed
				: originalFailures.length;
		const failed = Math.max(
			0,
			remainingFailures.length,
			originalFailed - skippedCount,
		);
		const passed =
			typeof record.passed === "number" && Number.isFinite(record.passed)
				? record.passed
				: 0;
		const pending =
			typeof record.pending === "number" &&
			Number.isFinite(record.pending)
				? record.pending
				: 0;

		/** @type {Record<string, any>} */
		const next = {
			...record,
			failures: remainingFailures,
			failed,
			notApplicableTests: skippedCount,
			notApplicableFailures: skippedFailures,
		};

		if (failed > 0) {
			next.state = "failed";
		} else if (passed > 0) {
			next.state = "passed";
			delete next.reason;
		} else if (pending > 0) {
			next.state = "pending";
		} else {
			next.state = "not_applicable";
			const reasons = [
				...new Set(skippedFailures.map((item) => item.reason)),
			];
			next.reason = `not_applicable: ${reasons.join("; ")}`;
		}

		return next;
	});

	const before = computeTotals(modules);
	const after = computeTotals(classifiedModules);
	/** @type {Record<string, number>} */
	const totalsPatch = {};

	for (const key of Object.keys(after)) {
		if (after[key] !== before[key]) {
			totalsPatch[key] = after[key];
		}
	}

	// Always present so a merged report has a stable `notApplicableTests` counter.
	totalsPatch.notApplicableTests = totalMatched;

	return {
		matched,
		modules: classifiedModules,
		totalsPatch,
		warnings,
	};
}

/**
 * Merge a `totalsPatch` into report totals, returning a new object. Call after
 * `finalizeReport(report)`; the patch holds absolute values.
 *
 * @template {Record<string, any>} T
 * @param {T} totals
 * @param {Record<string, number>} totalsPatch
 * @returns {T & Record<string, number>}
 */
export function mergeTotalsPatch(totals, totalsPatch) {
	return { ...(totals ?? {}), ...(totalsPatch ?? {}) };
}

/**
 * Exact declared counts per module (rules, exact titles, regex patterns) for
 * auditing the profile.
 *
 * @param {unknown} input profile object or rules array
 * @returns {{ rules: number, exactTitles: number, titlePatterns: number, modules: Array<{ module: string, rules: number, ruleIDs: string[], classes: string[], exactTitles: number, titlePatterns: number, requires: Array<{ ruleID: string, requires: Record<string, any> }> }> }}
 */
export function summarizeApplicabilityProfile(input) {
	const rules = normalizeApplicabilityRules(input);
	/** @type {Map<string, { module: string, rules: number, ruleIDs: string[], classes: string[], exactTitles: number, titlePatterns: number, requires: Array<{ ruleID: string, requires: Record<string, any> }> }>} */
	const byModule = new Map();

	for (const rule of rules) {
		let entry = byModule.get(rule.module);

		if (!entry) {
			entry = {
				classes: [],
				exactTitles: 0,
				module: rule.module,
				requires: [],
				ruleIDs: [],
				rules: 0,
				titlePatterns: 0,
			};
			byModule.set(rule.module, entry);
		}

		entry.rules += 1;
		entry.ruleIDs.push(rule.id);

		if (!entry.classes.includes(rule.class)) {
			entry.classes.push(rule.class);
		}

		entry.exactTitles += rule.titles.length;
		entry.titlePatterns += rule.patterns.length;

		if (Object.keys(rule.requires).length > 0) {
			entry.requires.push({
				requires: { ...rule.requires },
				ruleID: rule.id,
			});
		}
	}

	const modules = [...byModule.values()];

	return {
		exactTitles: modules.reduce(
			(total, entry) => total + entry.exactTitles,
			0,
		),
		modules,
		rules: rules.length,
		titlePatterns: modules.reduce(
			(total, entry) => total + entry.titlePatterns,
			0,
		),
	};
}

/**
 * Validate every declared title/pattern of a profile against report modules.
 * A title/regex that matches no failed test is an issue, so a typo cannot
 * silently fail. With `{ partial: true }`, rules for modules absent from the
 * report are skipped (targeted reruns); otherwise a missing module is an issue.
 *
 * @param {unknown} input profile object or rules array
 * @param {Array<Record<string, any>>} modules
 * @param {{ partial?: boolean }} [options]
 * @returns {{ ok: boolean, issues: Array<Record<string, any>>, counts: { rules: number, exactTitles: number, titlePatterns: number, matchedTests: number, byModule: Array<{ module: string, rules: number, exactTitles: number, titlePatterns: number, matchedTests: number, missing: number }> } }}
 */
export function validateApplicabilityProfile(input, modules, options = {}) {
	if (!Array.isArray(modules)) {
		throw new TypeError(
			"validateApplicabilityProfile expects the report's modules array",
		);
	}

	const partial = options.partial === true;
	const rules = normalizeApplicabilityRules(input);
	/** @type {Map<string, Record<string, any>>} */
	const records = new Map();

	for (const record of modules) {
		if (
			record &&
			typeof record.module === "string" &&
			!records.has(record.module)
		) {
			records.set(record.module, record);
		}
	}

	/** @type {Array<Record<string, any>>} */
	const issues = [];
	/** @type {Map<string, { module: string, rules: number, exactTitles: number, titlePatterns: number, matchedTests: number, missing: number }>} */
	const byModule = new Map();
	/** @type {Map<string, Map<string, string>>} */
	const claims = new Map();

	for (const rule of rules) {
		let entry = byModule.get(rule.module);

		if (!entry) {
			entry = {
				exactTitles: 0,
				matchedTests: 0,
				missing: 0,
				module: rule.module,
				rules: 0,
				titlePatterns: 0,
			};
			byModule.set(rule.module, entry);
		}

		entry.rules += 1;
		entry.exactTitles += rule.titles.length;
		entry.titlePatterns += rule.patterns.length;

		const record = records.get(rule.module);

		if (!record) {
			// A targeted run legitimately omits modules; only a full report treats
			// an absent rule module as an issue.
			if (!partial) {
				entry.missing += rule.titles.length + rule.patterns.length;
				issues.push({
					kind: "missing-module",
					message: `rule ${JSON.stringify(rule.id)}: module ${rule.module} is not present in the report`,
					module: rule.module,
					ruleID: rule.id,
				});
			}

			continue;
		}

		const failedTitles = new Set(
			(Array.isArray(record.failures) ? record.failures : [])
				.filter(
					(failure) =>
						failure &&
						failure.type === "test" &&
						typeof failure.title === "string",
				)
				.map((failure) => failure.title),
		);
		/** @type {Set<string>} */
		const matchedTitles = new Set();

		for (const title of rule.titles) {
			if (!failedTitles.has(title)) {
				entry.missing += 1;
				issues.push({
					kind: "missing-title",
					message: `rule ${JSON.stringify(rule.id)}: declared title ${JSON.stringify(title)} is not a failed test in ${rule.module}`,
					module: rule.module,
					ruleID: rule.id,
					title,
				});
				continue;
			}

			matchedTitles.add(title);
		}

		for (const pattern of rule.patterns) {
			const hits = [...failedTitles].filter((title) =>
				pattern.regex.test(title),
			);

			if (hits.length === 0) {
				entry.missing += 1;
				issues.push({
					kind: "unmatched-pattern",
					message: `rule ${JSON.stringify(rule.id)}: pattern /${pattern.source}/ matches no failed test in ${rule.module}`,
					module: rule.module,
					pattern: pattern.source,
					ruleID: rule.id,
				});
			} else {
				for (const hit of hits) {
					matchedTitles.add(hit);
				}
			}
		}

		let moduleClaims = claims.get(rule.module);

		if (!moduleClaims) {
			moduleClaims = new Map();
			claims.set(rule.module, moduleClaims);
		}

		for (const title of matchedTitles) {
			const owner = moduleClaims.get(title);

			if (owner !== undefined && owner !== rule.id) {
				issues.push({
					kind: "overlap",
					message: `rule ${JSON.stringify(rule.id)}: failed test ${JSON.stringify(title)} in ${rule.module} is already claimed by rule ${JSON.stringify(owner)}`,
					module: rule.module,
					ruleID: rule.id,
					title,
				});
			} else {
				moduleClaims.set(title, rule.id);
			}
		}

		entry.matchedTests += matchedTitles.size;
	}

	const countsByModule = [...byModule.values()];

	return {
		counts: {
			byModule: countsByModule,
			exactTitles: rules.reduce(
				(total, rule) => total + rule.titles.length,
				0,
			),
			matchedTests: countsByModule.reduce(
				(total, entry) => total + entry.matchedTests,
				0,
			),
			rules: rules.length,
			titlePatterns: rules.reduce(
				(total, rule) => total + rule.patterns.length,
				0,
			),
		},
		issues,
		ok: issues.length === 0,
	};
}
