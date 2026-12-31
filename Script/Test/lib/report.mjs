/**
 * # Script/Test/lib/report.mjs: the shared machine-readable test report
 *
 * Classification: test-harness mechanism; `land.test.report.v1` is an external
 * harness wire contract (JSON at the CI boundary), not a first-party Container row.
 *
 * ## Report schema (`land.test.report.v1`)
 *
 * ```json
 * {
 *   "schema": "land.test.report.v1",
 *   "generatedAt": "2026-12-27T12:00:00.000Z",
 *   "lane": "node",
 *   "variant": "Full",
 *   "package": { "name": "@codeeditorland/land", "version": "0.0.1" },
 *   "nodeVersion": "v26.15.1",
 *   "target": { "out": ".../out/vs", "manifest": ".../out/vs/land-test/manifest.json" },
 *   "manifest": { "schema": 1, "generator": "Rest Test::Stage", "roots": ["..."], "moduleCount": 9 },
 *   "selection": { "modules": null, "grep": null },
 *   "ok": true,
 *   "totals": {
 *     "modules": 9, "passed": 3, "failed": 0, "pending": 1, "notApplicable": 3,
 *     "passedModules": 5, "pendingModules": 0, "failedModules": 0,
 *     "errorModules": 0, "missingModules": 0, "emptyModules": 0, "filteredModules": 0
 *   },
 *   "errors": [],
 *   "warnings": [],
 *   "modules": [
 *     {
 *       "module": "vs/base/test/common/strings.test",
 *       "layer": "common",
 *       "kind": "test",
 *       "state": "passed",
 *       "passed": 3, "failed": 0, "pending": 0, "durationMs": 12,
 *       "failures": []
 *     },
 *     {
 *       "module": "vs/base/test/browser/foo.test",
 *       "layer": "browser",
 *       "kind": "test",
 *       "state": "not_applicable",
 *       "reason": "layer \"browser\" is ...",
 *       "passed": 0, "failed": 0, "pending": 0, "durationMs": 0,
 *       "failures": []
 *     }
 *   ]
 * }
 * ```
 *
 * Module states:
 * - `passed`: at least one test ran, none failed, not all were pending. After
 *   the declarative applicability overlay, a module whose only failures were
 *   classified `not_applicable` keeps its passes and becomes `passed` with
 *   `notApplicableTests` / `notApplicableFailures` recorded.
 * - `pending`: no failures, every selected test was skipped/pending.
 * - `failed`: at least one test or hook failed.
 * - `error`: the module could not be loaded or the host harness errored.
 * - `missing`: the manifest named the module but its compiled `.js` is absent,
 *   or `--module` named a module not in the manifest.
 * - `empty`: no grep was used and the module registered zero tests.
 * - `filtered`: grep was used and matched zero tests in this module.
 * - `not_applicable`: the host cannot run this module; `reason` is mandatory.
 *   Also used for a module whose only recorded test failures were classified
 *   by the applicability overlay (then `notApplicableTests > 0` and
 *   `notApplicableFailures` carries the annotated entries).
 *
 * Failure entries: `{ type: "test" | "hook" | "load" | "missing" | "empty" | "error", title, message, stack? }`.
 * `stack` is truncated to `MAX_STACK_LENGTH` characters to keep the report compact.
 *
 * `totals.passed/failed/pending` count tests (and failing hooks for `failed`);
 * `totals.notApplicable` and `totals.modules` count module entries.
 * `totals.notApplicableTests` counts individual failed tests classified by the
 * applicability overlay (present when the overlay ran).
 *
 * Optional provenance fields assigned by the Node lane:
 * - `applicability: { schema, profile, digest, matched }` — the declarative
 *   overlay profile (`land.test.applicability.v1`), its file SHA-256 and the
 *   number of failed tests classified as `not_applicable`.
 * - `nodeRuntime: { source: "sidecar"|"explicit"|"process", executable,
 *   version, major, triple? }` — the Node executable that ran the lane.
 * - `shards: { count, index }` — shard assignment; `index: null` on a merged
 *   report produced by `mergeShardReports`.
 *
 * `mergeShardReports(reports)` combines shard reports into one canonical
 * report: modules de-duplicated by id, errors/warnings de-duplicated,
 * `totals`/`ok` recomputed from the merged modules, and the global
 * zero-selection decision made once.
 *
 * ## Limits
 *
 * - The report builder does not know about lanes or hosts; lanes produce
 *   module entries and call `finalizeReport`.
 */

import fs from "node:fs";
import path from "node:path";

export const REPORT_SCHEMA = "land.test.report.v1";

export const MAX_STACK_LENGTH = 6000;

/** States that do not fail a run. */
export const PASSING_MODULE_STATES = Object.freeze([
	"passed",
	"pending",
	"filtered",
	"not_applicable",
]);

/** States that fail a run. */
export const FAILING_MODULE_STATES = Object.freeze([
	"failed",
	"error",
	"missing",
	"empty",
]);

/** Every module state this schema emits. */
export const MODULE_STATES = Object.freeze([
	...PASSING_MODULE_STATES,
	...FAILING_MODULE_STATES,
]);

/**
 * @param {unknown} value
 * @returns {number}
 */
function nonNegativeInteger(value) {
	return typeof value === "number" && Number.isFinite(value) && value >= 0
		? Math.round(value)
		: 0;
}

/**
 * Truncate a stack trace to keep the report compact.
 *
 * @param {unknown} stack
 * @returns {string | undefined}
 */
export function truncateStack(stack) {
	if (typeof stack !== "string" || stack.length === 0) {
		return undefined;
	}

	return stack.length > MAX_STACK_LENGTH
		? `${stack.slice(0, MAX_STACK_LENGTH)}\n... [truncated]`
		: stack;
}

/**
 * @param {unknown} error
 * @returns {{ message: string, stack?: string }}
 */
export function describeError(error) {
	if (error instanceof Error) {
		return { message: error.message, stack: truncateStack(error.stack) };
	}

	if (typeof error === "string") {
		return { message: error };
	}

	if (error && typeof error === "object") {
		const message =
			typeof error.message === "string" ? error.message : String(error);

		return { message, stack: truncateStack(error.stack) };
	}

	return { message: String(error) };
}

/**
 * Create a report skeleton with all top-level fields in a stable order.
 *
 * @param {{
 *   lane: string,
 *   variant?: string | null,
 *   packageIdentity?: { name: string, version: string | null } | null,
 *   nodeVersion?: string,
 *   target?: { out: string, manifest: string } | null,
 *   manifestInfo?: { schema: number, generator: string | null, roots: string[], moduleCount: number } | null,
 *   selection?: { modules: string[] | null, grep: string | null } | null,
 *   warnings?: string[],
 * }} options
 */
export function createReport({
	lane,
	variant = null,
	packageIdentity = null,
	nodeVersion = process.version,
	target = null,
	manifestInfo = null,
	selection = null,
	warnings = [],
}) {
	return {
		errors: [],
		generatedAt: new Date().toISOString(),
		lane,
		manifest: manifestInfo ?? null,
		modules: [],
		nodeVersion: nodeVersion ?? process.version,
		ok: false,
		package: packageIdentity ?? null,
		schema: REPORT_SCHEMA,
		selection: selection ?? { grep: null, modules: null },
		target: target ?? null,
		totals: computeTotals([]),
		variant: variant ?? null,
		warnings: [...warnings],
	};
}

/**
 * Build one module entry with a stable key order.
 *
 * @param {{
 *   module: string,
 *   layer?: string,
 *   kind?: string,
 *   state: string,
 *   reason?: string | null,
 *   passed?: number,
 *   failed?: number,
 *   pending?: number,
 *   durationMs?: number,
 *   failures?: Array<Record<string, unknown>>,
 *   tests?: Array<{ title: string, state: string, durationMs?: number }>,
 * }} input
 */
export function makeModuleResult({
	module,
	layer = "unknown",
	kind = "test",
	state,
	reason = null,
	passed = 0,
	failed = 0,
	pending = 0,
	durationMs = 0,
	failures = [],
	tests,
}) {
	if (!MODULE_STATES.includes(state)) {
		throw new Error(`unknown module state ${JSON.stringify(state)}`);
	}

	if (
		state === "not_applicable" &&
		(typeof reason !== "string" || reason.length === 0)
	) {
		throw new Error(`module ${module} is not_applicable without a reason`);
	}

	/** @type {Record<string, unknown>} */
	const result = {
		kind,
		layer,
		module,
		state,
	};

	if (typeof reason === "string" && reason.length > 0) {
		result.reason = reason;
	}

	result.passed = nonNegativeInteger(passed);
	result.failed = nonNegativeInteger(failed);
	result.pending = nonNegativeInteger(pending);
	result.durationMs = nonNegativeInteger(durationMs);
	result.failures = failures.map((failure) => ({ ...failure }));

	if (Array.isArray(tests)) {
		result.tests = tests.map((test) => ({
			durationMs: nonNegativeInteger(test.durationMs),
			state: String(test.state),
			title: String(test.title),
		}));
	}

	return result;
}

/**
 * Compute report totals from module entries.
 *
 * @param {Array<Record<string, any>>} modules
 */
export function computeTotals(modules) {
	/** @type {Record<string, number>} */
	const totals = {
		emptyModules: 0,
		errorModules: 0,
		failed: 0,
		failedModules: 0,
		filteredModules: 0,
		missingModules: 0,
		modules: modules.length,
		notApplicable: 0,
		passed: 0,
		passedModules: 0,
		pending: 0,
		pendingModules: 0,
	};

	for (const module of modules) {
		totals.passed += nonNegativeInteger(module.passed);
		totals.failed += nonNegativeInteger(module.failed);
		totals.pending += nonNegativeInteger(module.pending);

		switch (module.state) {
			case "passed":
				totals.passedModules++;
				break;
			case "pending":
				totals.pendingModules++;
				break;
			case "failed":
				totals.failedModules++;
				break;
			case "error":
				totals.errorModules++;
				break;
			case "missing":
				totals.missingModules++;
				break;
			case "empty":
				totals.emptyModules++;
				break;
			case "filtered":
				totals.filteredModules++;
				break;
			case "not_applicable":
				totals.notApplicable++;
				break;
			default:
				break;
		}
	}

	return totals;
}

/**
 * Fill in totals and `ok`, then return the same report object.
 *
 * A run is ok when it has no top-level errors, no failing module states, and
 * either selected at least one test or had only host-inapplicable modules
 * (the expected-empty case). Lanes add a top-level error for unexpected zero
 * test selections.
 *
 * @template {Record<string, any>} T
 * @param {T} report
 * @returns {T}
 */
export function finalizeReport(report) {
	const totals = computeTotals(report.modules);
	const selectedTests = totals.passed + totals.failed + totals.pending;
	const expectedEmpty =
		report.modules.length > 0 &&
		report.modules.every((module) => module.state === "not_applicable");
	const failingModules = report.modules.filter((module) =>
		FAILING_MODULE_STATES.includes(module.state),
	).length;

	report.totals = totals;
	report.ok =
		report.errors.length === 0 &&
		failingModules === 0 &&
		(selectedTests > 0 || expectedEmpty);

	return report;
}

/**
 * Prefer the record that actually ran tests when two shards both reported the
 * same module id. Host-inapplicable/missing entries are identical in every
 * shard and keep the first record.
 *
 * @param {Record<string, any>} current
 * @param {Record<string, any>} candidate
 */
function preferModuleRecord(current, candidate) {
	const score = (record) =>
		(nonNegativeInteger(record.passed) +
			nonNegativeInteger(record.failed) +
			nonNegativeInteger(record.pending)) *
			1000 +
		(Array.isArray(record.failures) ? record.failures.length : 0) * 10 +
		(record.durationMs > 0 ? 1 : 0);

	return score(candidate) > score(current) ? candidate : current;
}

/**
 * Merge shard reports produced by `runNodeLane({ shardIndex, shardCount })`
 * into one `land.test.report.v1` report.
 *
 * - Modules are de-duplicated by module id in first-seen order; carried
 *   (non-runnable) entries repeated by every shard collapse to one.
 * - Errors and warnings are concatenated in shard order and de-duplicated.
 * - `totals` and `ok` are recomputed from the merged modules, then
 *   `notApplicableTests` is restored from the per-module overlay counters.
 * - `applicability.matched` is summed across shards.
 * - The global zero-selection error is decided once here, not per shard.
 *
 * @param {Array<Record<string, any>>} reports
 * @param {{ grep?: string | null }} [options]
 * @returns {Record<string, any>}
 */
export function mergeShardReports(reports, options = {}) {
	if (!Array.isArray(reports) || reports.length === 0) {
		throw new TypeError(
			"mergeShardReports expects a non-empty report array",
		);
	}

	const base = reports[0];
	/** @type {Record<string, any>} */
	const merged = {
		...base,
		errors: [],
		generatedAt: new Date().toISOString(),
		modules: [],
		ok: false,
		totals: computeTotals([]),
		warnings: [],
	};
	delete merged.applicability;
	delete merged.shards;

	/** @type {Map<string, Record<string, any>>} */
	const byID = new Map();
	/** @type {string[]} */
	const order = [];
	/** @type {Array<Record<string, any>>} */
	const anonymous = [];

	for (const report of reports) {
		for (const record of Array.isArray(report?.modules)
			? report.modules
			: []) {
			if (!record || typeof record !== "object") {
				continue;
			}

			if (
				typeof record.module !== "string" ||
				record.module.length === 0
			) {
				anonymous.push(record);
				continue;
			}

			const existing = byID.get(record.module);

			if (existing) {
				byID.set(record.module, preferModuleRecord(existing, record));
			} else {
				byID.set(record.module, record);
				order.push(record.module);
			}
		}
	}

	merged.modules = [
		...order.map((moduleID) => byID.get(moduleID)),
		...anonymous,
	];

	const seenErrors = new Set();
	const seenWarnings = new Set();

	for (const report of reports) {
		for (const error of Array.isArray(report?.errors)
			? report.errors
			: []) {
			if (!seenErrors.has(error)) {
				seenErrors.add(error);
				merged.errors.push(error);
			}
		}

		for (const warning of Array.isArray(report?.warnings)
			? report.warnings
			: []) {
			if (!seenWarnings.has(warning)) {
				seenWarnings.add(warning);
				merged.warnings.push(warning);
			}
		}
	}

	const applicability = reports
		.map((report) => report?.applicability)
		.filter((entry) => entry && typeof entry === "object");

	if (applicability.length > 0) {
		merged.applicability = {
			...applicability[0],
			matched: applicability.reduce(
				(total, entry) => total + nonNegativeInteger(entry.matched),
				0,
			),
		};
	}

	const notApplicableTests = merged.modules.reduce(
		(total, module) =>
			total + nonNegativeInteger(module.notApplicableTests),
		0,
	);
	const withApplicability =
		applicability.length > 0 || notApplicableTests > 0;

	merged.shards = { count: reports.length, index: null };
	finalizeReport(merged);

	const selectedTests =
		merged.totals.passed + merged.totals.failed + merged.totals.pending;
	const allNotApplicable =
		merged.modules.length > 0 &&
		merged.modules.every((module) => module.state === "not_applicable");
	const hasFailingModule = merged.modules.some((module) =>
		FAILING_MODULE_STATES.includes(module.state),
	);
	const grep = options.grep ?? merged.selection?.grep ?? null;

	if (selectedTests === 0 && !allNotApplicable) {
		if (grep !== null && grep !== undefined) {
			merged.errors.push(`grep ${JSON.stringify(grep)} matched no tests`);
		} else if (!hasFailingModule) {
			merged.errors.push("no tests were selected");
		}

		finalizeReport(merged);
	}

	if (withApplicability) {
		merged.totals.notApplicableTests = notApplicableTests;
	}

	return merged;
}

/**
 * Write a report to disk (or return its text when `reportPath` is `-`).
 *
 * @param {string} reportPath
 * @param {Record<string, any>} report
 * @param {string} [cwd]
 * @returns {{ path: string, text: string }}
 */
export function writeReport(reportPath, report, cwd = process.cwd()) {
	const text = `${JSON.stringify(report, null, 2)}\n`;

	if (reportPath === "-") {
		return { path: "-", text };
	}

	const absolute = path.resolve(cwd, reportPath);

	fs.mkdirSync(path.dirname(absolute), { recursive: true });
	fs.writeFileSync(absolute, text, "utf8");

	return { path: absolute, text };
}
