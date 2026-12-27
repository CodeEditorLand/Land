/**
 * # Script/Test/lib/eligibility.mjs: which staged modules a lane may run
 *
 * ## Contract
 *
 * - `NODE_EXCLUDE_GLOBS`: the upstream Node runner's explicit exclusion globs
 *   (`Dependency/Microsoft/Dependency/Editor/test/unit/node/index.ts`,
 *   `excludeGlobs`), kept verbatim.
 * - `matchesGlob(path, pattern)`: dependency-free matcher for the glob forms
 *   the upstream rules use (`**`, `*`, `?`, `{a,b}` and character classes).
 * - `nodeEligibility(module) -> { applicable, reason? }`: the Node lane's
 *   host-eligibility decision, with an explicit reason for every
 *   `not_applicable` module.
 *   A manifest module whose `runtime.available` is false (Rest
 *   `Test::Stage::Runtime` could not stage a required test-only package) is
 *   `not_applicable` with the staged runtime reason, never loaded or failed.
 * - `BENIGN_EMPTY_MODULES` / `benignEmptyReason(moduleID)`: the narrow,
 *   documented allowlist of upstream Node test modules that register zero
 *   tests by design (perf gates, env gates, helper-only or placeholder files).
 *   Upstream's single Mocha run does not fail when a module adds no tests, so
 *   these are reported `not_applicable` instead of failing `empty`; any other
 *   zero-test module still fails.
 *
 * ## Rules
 *
 * 1. A module whose `kind` is not `test`/`unit` is not runnable.
 * 2. Explicit manifest host eligibility (`hosts`, ...) wins over the layer
 *    heuristic: the module is Node-eligible only when the list names `node`
 *    or a universal alias (`all`, `any`, `both`, `common`, `universal`, `*`).
 * 3. Without explicit hosts: `layer: "browser"` and `layer: "electron"` are
 *    not Node-applicable. `common`, `node` and `unknown` fall through to the
 *    path rules.
 * 4. A module must match the upstream Node test glob
 *    `**\/test/**\/*.test.js`, and must not match any upstream exclusion glob.
 *    Matching modules are reported `not_applicable` with the matching glob as
 *    the reason; they are never counted as passing.
 */

import { toUpstreamTestPath, UPSTREAM_NODE_TEST_GLOB } from "./manifest.mjs";

/** The upstream Node runner's explicit exclusion globs, verbatim. */
export const NODE_EXCLUDE_GLOBS = Object.freeze([
	"**/{browser,electron-browser,electron-main,electron-utility}/**/*.test.js",
	"**/vs/platform/environment/test/node/nativeModules.test.js",
	"**/vs/base/parts/storage/test/node/storage.test.js",
	"**/vs/workbench/contrib/testing/test/**",
	"**/vs/sessions/test/web.test.js",
]);

/** Host aliases that mean "this module can run on the Node lane". */
const NODE_HOST_ALIASES = new Set([
	"node",
	"nodejs",
	"node.js",
	"node-lane",
	"node_lane",
	"all",
	"any",
	"both",
	"common",
	"universal",
	"*",
]);

/** Layer names that are only runnable outside the Node lane. */
const NON_NODE_LAYERS = new Map([
	[
		"browser",
		"browser-only (upstream Node runner skips browser test layers)",
	],
	["electron", "Electron-only (electron-oracle/browser lanes, not Node)"],
]);

const BROWSER_ELECTRON_DIRS =
	/(^|\/)(browser|electron-browser|electron-main|electron-utility)\//;

/**
 * Escape one regex metacharacter.
 *
 * @param {string} character
 * @returns {string}
 */
function escapeRegex(character) {
	return /[\\^$.*+?()[\]{}|]/.test(character) ? `\\${character}` : character;
}

/**
 * Translate a glob to a regex source (without anchors).
 *
 * @param {string} pattern
 * @returns {string}
 */
function globSource(pattern) {
	let index = 0;
	let source = "";

	while (index < pattern.length) {
		const character = pattern[index];

		if (character === "*") {
			if (pattern[index + 1] === "*") {
				while (pattern[index] === "*") {
					index++;
				}

				if (pattern[index] === "/") {
					index++;
					source += "(?:.*/)?";
				} else {
					source += ".*";
				}
			} else {
				index++;
				source += "[^/]*";
			}
		} else if (character === "?") {
			index++;
			source += "[^/]";
		} else if (character === "{") {
			let depth = 1;
			let end = index + 1;

			while (end < pattern.length && depth > 0) {
				if (pattern[end] === "{") {
					depth++;
				} else if (pattern[end] === "}") {
					depth--;
				}

				end++;
			}

			if (depth !== 0) {
				index++;
				source += "\\{";
				continue;
			}

			const inner = pattern.slice(index + 1, end - 1);
			/** @type {string[]} */
			const parts = [];
			let current = "";
			let nested = 0;

			for (const partCharacter of inner) {
				if (partCharacter === "{") {
					nested++;
				} else if (partCharacter === "}") {
					nested--;
				}

				if (partCharacter === "," && nested === 0) {
					parts.push(current);
					current = "";
				} else {
					current += partCharacter;
				}
			}

			parts.push(current);
			source += `(?:${parts.map((part) => globSource(part)).join("|")})`;
			index = end;
		} else if (character === "[") {
			let end = index + 1;

			while (end < pattern.length && pattern[end] !== "]") {
				end++;
			}

			if (end >= pattern.length) {
				index++;
				source += "\\[";
			} else {
				let characterClass = pattern.slice(index + 1, end);

				if (characterClass.startsWith("!")) {
					characterClass = `^${characterClass.slice(1)}`;
				}

				source += `[${characterClass.replace(/\\/g, "\\\\")}]`;
				index = end + 1;
			}
		} else {
			index++;
			source += escapeRegex(character);
		}
	}

	return source;
}

/**
 * Whether a slash-normalised path matches a glob pattern.
 *
 * @param {string} filePath
 * @param {string} pattern
 * @returns {boolean}
 */
export function matchesGlob(filePath, pattern) {
	const normalised = String(filePath).replace(/\\/g, "/");

	return new RegExp(`^${globSource(pattern)}$`).test(normalised);
}

/**
 * Decide whether a manifest module can run on the Node lane.
 *
 * @param {{ module: string, layer?: string, kind?: string, hosts?: string[] | null, runtime?: { available?: boolean, reason?: string | null } | null }} module
 * @returns {{ applicable: true } | { applicable: false, reason: string }}
 */
export function nodeEligibility(module) {
	const moduleID = module.module;
	const layer = module.layer ?? "unknown";
	const kind = module.kind ?? "test";

	if (module.runtime && module.runtime.available === false) {
		const runtimeReason =
			typeof module.runtime.reason === "string" &&
			module.runtime.reason.length > 0
				? module.runtime.reason
				: `test runtime unavailable for module ${moduleID}`;

		return {
			applicable: false,
			reason: runtimeReason,
		};
	}

	if (kind !== "test" && kind !== "unit") {
		return {
			applicable: false,
			reason: `manifest kind "${kind}" is not a runnable test module`,
		};
	}

	if (Array.isArray(module.hosts)) {
		if (module.hosts.length === 0) {
			return {
				applicable: false,
				reason: "manifest host eligibility lists no hosts",
			};
		}

		if (!module.hosts.some((host) => NODE_HOST_ALIASES.has(host))) {
			return {
				applicable: false,
				reason: `manifest host eligibility excludes the node lane (hosts: ${module.hosts.join(", ")})`,
			};
		}
	} else if (NON_NODE_LAYERS.has(layer)) {
		return {
			applicable: false,
			reason: `layer "${layer}" is ${NON_NODE_LAYERS.get(layer)}`,
		};
	}

	const upstreamPath = toUpstreamTestPath(moduleID);

	if (!matchesGlob(upstreamPath, UPSTREAM_NODE_TEST_GLOB)) {
		return {
			applicable: false,
			reason: `path does not match the upstream Node test glob ${UPSTREAM_NODE_TEST_GLOB}`,
		};
	}

	for (const pattern of NODE_EXCLUDE_GLOBS) {
		if (matchesGlob(upstreamPath, pattern)) {
			const browserElectron = BROWSER_ELECTRON_DIRS.test(upstreamPath);

			return {
				applicable: false,
				reason: `excluded by upstream Node runner glob ${pattern}${browserElectron ? " (browser/electron-only path)" : ""}`,
			};
		}
	}

	return { applicable: true };
}

/**
 * Upstream Node test modules that register zero tests by design. Each entry
 * records why the module is benign; the runner only consults this list when a
 * module loaded cleanly and registered no tests (a load error or failing hook
 * still fails). Deliberately narrow: an unlisted zero-test module remains an
 * `empty` failure so staging or compilation gaps are never hidden.
 *
 * @type {Readonly<Record<string, string>>}
 */
export const BENIGN_EMPTY_MODULES = Object.freeze({
	"vs/base/test/common/filters.perf.test":
		"benign zero-test module: performance benchmark is disabled at compile time (`_enablePerf = false`), so upstream registers no tests",
	"vs/base/test/node/uri.perf.test":
		"benign zero-test module: performance benchmark is commented out behind an unconditional early return (`if (1) return;`), so upstream registers no tests",
	"vs/platform/agentHost/test/node/mapSessionEvents.perf.test":
		"benign zero-test module: performance benchmark only registers its suite when VSCODE_AGENT_HOST_EVENTS_JSONL is set, so upstream registers no tests by default",
	"vs/workbench/contrib/themes/test/node/colorRegistryExport.test":
		"benign zero-test module: environment-gated export helper only registers a test when VSCODE_COLOR_REGISTRY_EXPORT is set, so upstream registers no tests by default",
	"vs/platform/agentHost/test/node/pluginStorage.test":
		"benign zero-test module: placeholder only; plugin storage logic was folded into AgentPluginManager (covered by agentPluginManager.test), so upstream registers no tests",
	"vs/workbench/services/textfile/test/common/textFileService.io.test":
		"benign zero-test module: helper-only module exporting createSuite for sibling textFileService tests, so upstream registers no tests at module load",
});

/**
 * The benign zero-test reason for a module id, or `null` when the module is
 * not on the allowlist.
 *
 * @param {string} moduleID
 * @returns {string | null}
 */
export function benignEmptyReason(moduleID) {
	return Object.hasOwn(BENIGN_EMPTY_MODULES, moduleID)
		? BENIGN_EMPTY_MODULES[moduleID]
		: null;
}
