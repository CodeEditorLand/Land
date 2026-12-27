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
 * @param {{ module: string, layer?: string, kind?: string, hosts?: string[] | null }} module
 * @returns {{ applicable: true } | { applicable: false, reason: string }}
 */
export function nodeEligibility(module) {
	const moduleId = module.module;
	const layer = module.layer ?? "unknown";
	const kind = module.kind ?? "test";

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

	const upstreamPath = toUpstreamTestPath(moduleId);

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
