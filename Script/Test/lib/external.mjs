/**
 * # Script/Test/lib/external.mjs: shared adapter for host-run module reports
 *
 * Browser/WebView and Electron-oracle lanes run modules in another process or
 * host and hand back one report per module. This module converts those host
 * reports into the same `land.test.report.v1` shape the Node lane emits, so
 * consumers read one schema for every lane.
 *
 * The existing workbench harness (`Element/Sky/Source/Workbench/TestHarness`)
 * emits one report per module with:
 *
 * ```json
 * {
 *   "schema": 1, "module": "vs/...", "layer": "common", "host": "workbench-iframe",
 *   "state": "passed | failed | errored", "passed": 1, "failed": 0, "pending": 0,
 *   "filtered": 0, "duration_ms": 12,
 *   "failures": [{ "suite": "...", "title": "...", "full_title": "...", "message": "...", "stack": "..." }],
 *   "error": null
 * }
 * ```
 *
 * `adaptWorkbenchModuleReport` maps that shape (and close variants) onto a
 * module entry; `buildExternalLaneReport` merges entries into a full report.
 * A browser/Electron adapter should collect the host reports and call these;
 * it must not invent its own report format or a competing browser harness.
 *
 * ## Limits
 *
 * - This is an adapter only: it does not launch a browser, WebView, Mountain,
 *   or Electron. The lane CLIs are stubs until a host adapter is wired.
 */

import { deriveLayer, normalizeLayer, normalizeModuleId } from "./manifest.mjs";
import {
	createReport,
	describeError,
	finalizeReport,
	makeModuleResult,
	truncateStack,
} from "./report.mjs";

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
 * Convert one host report (Sky workbench harness shape) to a module entry.
 *
 * @param {Record<string, any>} raw
 * @param {{ module?: string, layer?: string }} [fallback]
 * @returns {ReturnType<typeof makeModuleResult>}
 */
export function adaptWorkbenchModuleReport(raw, fallback = {}) {
	if (!raw || typeof raw !== "object") {
		throw new TypeError(
			"adaptWorkbenchModuleReport: expected a host report object",
		);
	}

	const moduleId = normalizeModuleId(raw.module ?? fallback.module ?? "");

	if (!moduleId) {
		throw new TypeError(
			"adaptWorkbenchModuleReport: host report has no module id",
		);
	}

	const rawLayer =
		typeof raw.layer === "string" &&
		raw.layer.length > 0 &&
		raw.layer !== "unknown"
			? raw.layer
			: fallback.layer;
	const layer = rawLayer
		? normalizeLayer(rawLayer, moduleId)
		: deriveLayer(moduleId);
	const passed = nonNegativeInteger(raw.passed);
	const failed = nonNegativeInteger(raw.failed);
	const pending = nonNegativeInteger(raw.pending);
	const rawState =
		typeof raw.state === "string" ? raw.state.toLowerCase() : "";

	/** @type {string} */
	let state;

	if (rawState === "passed") {
		state = passed === 0 && pending > 0 ? "pending" : "passed";
	} else if (rawState === "failed") {
		state = "failed";
	} else if (rawState === "errored" || rawState === "error") {
		state = "error";
	} else if (rawState === "not_applicable") {
		state = "not_applicable";
	} else if (failed > 0) {
		state = "failed";
	} else {
		state = "error";
	}

	/** @type {Array<Record<string, unknown>>} */
	const failures = [];

	if (Array.isArray(raw.failures)) {
		for (const failure of raw.failures) {
			if (!failure || typeof failure !== "object") {
				continue;
			}

			const title = String(
				failure.full_title ?? failure.fullTitle ?? failure.title ?? "",
			);
			const suite = String(failure.suite ?? "");
			const looksLikeHook =
				typeof failure.type === "string"
					? failure.type.toLowerCase() === "hook"
					: /\((?:suiteSetup|suiteTeardown|hook)\)\s*$/.test(title);

			/** @type {Record<string, unknown>} */
			const entry = {
				message: String(failure.message ?? ""),
				title: title || suite || moduleId,
				type: looksLikeHook ? "hook" : "test",
			};
			const stack = truncateStack(failure.stack);

			if (stack) {
				entry.stack = stack;
			}

			failures.push(entry);
		}
	}

	if (raw.error) {
		const error = describeError(raw.error);
		/** @type {Record<string, unknown>} */
		const entry = { message: error.message, title: moduleId, type: "load" };

		if (error.stack) {
			entry.stack = error.stack;
		}

		failures.push(entry);
	}

	const reason =
		typeof raw.reason === "string" && raw.reason.length > 0
			? raw.reason
			: state === "not_applicable"
				? "reported not applicable by the host adapter"
				: null;

	/** @type {Record<string, unknown>} */
	const input = {
		durationMs: nonNegativeInteger(raw.durationMs ?? raw.duration_ms),
		failed,
		failures,
		kind: typeof raw.kind === "string" ? raw.kind : "test",
		layer,
		module: moduleId,
		passed,
		pending,
		reason,
		state,
	};

	if (Array.isArray(raw.tests)) {
		input.tests = raw.tests;
	}

	return makeModuleResult(/** @type {any} */ (input));
}

/**
 * Build a complete `land.test.report.v1` from per-module host reports.
 *
 * @param {{
 *   lane: string,
 *   variant?: string | null,
 *   packageIdentity?: { name: string, version: string | null } | null,
 *   nodeVersion?: string,
 *   target?: { out: string, manifest: string } | null,
 *   manifestInfo?: { schema: number, generator: string | null, roots: string[], moduleCount: number } | null,
 *   selection?: { modules: string[] | null, grep: string | null } | null,
 *   moduleReports?: Array<Record<string, any>>,
 *   errors?: string[],
 *   warnings?: string[],
 * }} options
 */
export function buildExternalLaneReport({
	lane,
	variant = null,
	packageIdentity = null,
	nodeVersion = process.version,
	target = null,
	manifestInfo = null,
	selection = null,
	moduleReports = [],
	errors = [],
	warnings = [],
}) {
	const report = createReport({
		lane,
		manifestInfo,
		nodeVersion,
		packageIdentity,
		selection,
		target,
		variant,
		warnings,
	});

	report.modules = moduleReports.map((raw) =>
		adaptWorkbenchModuleReport(raw),
	);
	report.errors = [...errors];

	return finalizeReport(report);
}
