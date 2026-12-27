/**
 * # Script/Test/lib/browser-eligibility.mjs: which staged modules the browser lane may run
 *
 * ## Contract
 *
 * - `browserEligibility(module, rawEntry?) -> { applicable: true } |
 *   { applicable: false, reason }`: host-eligibility decision for the browser
 *   lane.
 * - `browserRequirementAssets(rawEntry) -> Array<{ asset, packageName }>`:
 *   vendored browser assets a module's direct requirements need.
 *
 * ## Rules (schema-2 first, schema-1 fallback)
 *
 * 1. A module whose `kind` is not `test`/`unit` is not runnable.
 * 2. Schema-2 `requirements.electron` or `requirements.nodeBuiltin` makes a
 *    module browser-inapplicable even if a host list was hand-edited.
 * 3. Explicit manifest host eligibility (`hosts`, normalised by
 *    `parseManifest` from schema-2 `host: { browser, node, electron,
 *    electronOnly }`) wins over the layer heuristic: the module is
 *    browser-eligible only when the list names `browser`/`web`/`webview` or a
 *    universal alias (`all`, `any`, `both`, `universal`, `*`). An explicit
 *    empty list means no host.
 * 4. Without explicit hosts (schema 1): `layer: "node"` and `layer:
 *    "electron"` are not browser-applicable. `common`, `browser` and
 *    `unknown` fall through to the upstream browser-runner path rule: a
 *    module under a `node`, `electron-browser`, `electron-main` or
 *    `electron-utility` segment is excluded.
 *
 * Ineligible modules are reported `not_applicable` with a reason and are never
 * sent to the browser or WebView.
 */

import { toUpstreamTestPath } from "./manifest.mjs";

/** Host aliases that mean "this module can run on the browser lane". */
export const BROWSER_HOST_ALIASES = Object.freeze([
	"browser",
	"web",
	"webview",
	"webview2",
	"workbench",
	"renderer",
	"chromium",
	"all",
	"any",
	"both",
	"universal",
	"*",
]);

/** Path segments the upstream browser runner excludes. */
export const BROWSER_EXCLUDED_SEGMENTS = Object.freeze([
	"node",
	"electron-browser",
	"electron-main",
	"electron-utility",
]);

/** Vendored browser assets keyed by the schema-2 requirement flag. */
export const REQUIREMENT_ASSETS = Object.freeze({
	sinon: { asset: "sinon-esm.js", packageName: "sinon" },
	sinonTest: { asset: "sinon-test-es.js", packageName: "sinon-test" },
});

/**
 * Decide whether a manifest module can run on the browser lane.
 *
 * @param {{ module: string, layer?: string, kind?: string, hosts?: string[] | null }} module
 * @param {Record<string, any> | null} [rawEntry] raw schema-2 manifest entry
 * @returns {{ applicable: true } | { applicable: false, reason: string }}
 */
export function browserEligibility(module, rawEntry = null) {
	const moduleId = String(module?.module ?? "");
	const layer = module?.layer ?? "unknown";
	const kind = module?.kind ?? "test";
	const requirements =
		rawEntry && typeof rawEntry.requirements === "object"
			? rawEntry.requirements
			: null;

	if (kind !== "test" && kind !== "unit") {
		return {
			applicable: false,
			reason: `manifest kind "${kind}" is not a runnable test module`,
		};
	}

	if (requirements?.electron === true) {
		return {
			applicable: false,
			reason: "module imports Electron (requirements.electron); the browser lane cannot load it",
		};
	}

	if (requirements?.nodeBuiltin === true) {
		return {
			applicable: false,
			reason: "module imports a Node builtin (requirements.nodeBuiltin); the browser lane cannot load it",
		};
	}

	if (Array.isArray(module?.hosts)) {
		if (module.hosts.length === 0) {
			return {
				applicable: false,
				reason: "manifest host eligibility lists no hosts",
			};
		}

		if (
			!module.hosts.some((host) => BROWSER_HOST_ALIASES.includes(host))
		) {
			return {
				applicable: false,
				reason: `manifest host eligibility excludes the browser lane (hosts: ${module.hosts.join(", ")})`,
			};
		}

		return { applicable: true };
	}

	if (layer === "node") {
		return {
			applicable: false,
			reason: 'layer "node" is node-only (the upstream browser runner skips node test layers)',
		};
	}

	if (layer === "electron") {
		return {
			applicable: false,
			reason: 'layer "electron" is Electron-only (not the browser lane)',
		};
	}

	const upstreamPath = toUpstreamTestPath(moduleId);
	const excluded = BROWSER_EXCLUDED_SEGMENTS.find((segment) =>
		upstreamPath.split("/").includes(segment),
	);

	if (excluded) {
		return {
			applicable: false,
			reason: `path segment "${excluded}" is excluded by the upstream browser runner`,
		};
	}

	return { applicable: true };
}

/**
 * Vendored browser assets needed by a schema-2 module entry's direct
 * requirements. Schema-1 entries have no requirements and need no check.
 *
 * @param {Record<string, any> | null | undefined} rawEntry
 * @returns {Array<{ asset: string, packageName: string }>}
 */
export function browserRequirementAssets(rawEntry) {
	const requirements =
		rawEntry && typeof rawEntry.requirements === "object"
			? rawEntry.requirements
			: null;

	if (!requirements) {
		return [];
	}

	/** @type {Array<{ asset: string, packageName: string }>} */
	const assets = [];

	for (const [flag, entry] of Object.entries(REQUIREMENT_ASSETS)) {
		if (requirements[flag] === true) {
			assets.push({ ...entry });
		}
	}

	return assets;
}
