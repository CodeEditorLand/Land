/**
 * Maintain/Update/Program/Policy.ts - the resolved update policy.
 *
 * The policy is the single authority for what the update pass may do. This
 * module is the only place that knows the three modes and what each one
 * permits, so a script never carries a version or a flag of its own.
 *
 * MODES
 *
 *   defined  (default) - the manifests are the authority. `cargo update`
 *            refreshes within the declared ranges; nothing is rewritten;
 *            `cargo upgrade` and `ncu` are refused. This is the safe pass a
 *            maintainer runs after landing a feature.
 *
 *   outdated - the committed tree is the authority, including the vendored
 *            Dependency/ pins. A fresh clone that wants the exact versions
 *            this repo shipped installs with frozen lockfiles and no
 *            rewrite. Nothing is updated; the run reports what drifted.
 *
 *   latest   - the registry is the authority. Declared versions are
 *            rewritten to the newest allowed release: `cargo upgrade
 *            --incompatible` and `ncu -u`. Chain dependencies (Registry.ts)
 *            stay governed by Registry.effectiveLatest. Reaching inside
 *            Dependency/<Vendor>/Dependency/* needs dangerous.dependents.
 *
 * RESOLUTION ORDER
 *
 *   DEFAULT_POLICY <- Policy.json <- Registry.ts chain rules <- CLI flags
 *
 * Later wins. A missing Policy.json is not an error (the defaults are a
 * complete policy); a malformed one is, because a silently ignored policy
 * key is a policy that does not exist.
 */

import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";

export type Mode = "defined" | "outdated" | "latest";

export type Ecosystem = "cargo" | "npm" | "python";

export interface ScopePolicy {
	roots: string[];
	extra: string[];
	exclude: string[];
}

export interface DangerousPolicy {
	dependents: boolean;
	allow: string[];
	/** Fork roots dangerous mode may enter, relative to Land/. */
	repos: string[];
}

export interface CargoPolicy {
	incompatible: boolean;
	ignoreRustVersion: boolean;
	expandVersions: boolean;
	/** How a chain pin is written: `=X.Y.Z` or a bare `X.Y.Z` (caret). */
	pinStyle: "exact" | "caret";
	reject: string[];
	allow: string[];
}

export interface NpmPolicy {
	depGroups: string[];
	concurrency: number;
	target: string;
	reject: string[];
	allow: string[];
}

export interface PythonPolicy {
	manager: "none" | "uv" | "pip";
	reject: string[];
	allow: string[];
}

export interface VerifyPolicy {
	command: string;
	timeout: number;
}

/**
 * Which dependencies Land governs itself. `chain` is the patched/vendored
 * set; `effectiveLatest` is Land's decision for each of them. Kept inside the
 * policy so one file overrides every version in the tree.
 */
export interface RegistryPolicy {
	protoOrdinate: string;
	providers: string[];
	chain: string[];
	effectiveLatest: Record<string, string>;
	fallback: string;
}

export interface Policy {
	version: number;
	mode: Mode;
	scope: ScopePolicy;
	dangerous: DangerousPolicy;
	cargo: CargoPolicy;
	npm: NpmPolicy;
	python: PythonPolicy;
	verify: VerifyPolicy;
	registry: RegistryPolicy;
}

/** The defaults are a complete, working policy. */
export const DEFAULT_POLICY: Policy = {
	version: 1,
	mode: "defined",
	scope: {
		roots: [".", "Element"],
		extra: [],
		exclude: [
			"Dependency",
			"Documentation",
			"node_modules",
			"Target",
			"target",
			"dist",
			"build",
			"Archive",
			"Generated",
			".turbo",
			".astro",
			".next",
			".swc",
			".parcel-cache",
			".git",
		],
	},
	dangerous: {
		dependents: false,
		allow: [],
		repos: ["Dependency/Tauri/Dependency"],
	},
	cargo: {
		incompatible: true,
		ignoreRustVersion: true,
		expandVersions: true,
		pinStyle: "exact",
		reject: [],
		allow: [],
	},
	npm: {
		depGroups: ["prod", "dev", "optional", "peer", "bundle"],
		concurrency: 12,
		target: "latest",
		reject: [],
		allow: [],
	},
	python: { manager: "none", reject: [], allow: [] },
	verify: { command: "", timeout: 900 },
	registry: {
		protoOrdinate: "",
		providers: [],
		chain: [],
		effectiveLatest: {},
		fallback: "ncu",
	},
};

const MODES: Mode[] = ["defined", "outdated", "latest"];

/** Unknown keys are rejected: an ignored policy key is a silent lie. */
const KNOWN_TOP_LEVEL = new Set([
	"$schema",
	"comment",
	"version",
	"mode",
	"scope",
	"dangerous",
	"cargo",
	"npm",
	"python",
	"verify",
	"registry",
]);

const isObject = (value: unknown): value is Record<string, unknown> =>
	typeof value === "object" && value !== null && !Array.isArray(value);

const asArray = (value: unknown, fallback: string[]): string[] =>
	Array.isArray(value)
		? value.filter((x): x is string => typeof x === "string")
		: fallback;

const asBoolean = (value: unknown, fallback: boolean): boolean =>
	typeof value === "boolean" ? value : fallback;

const asNumber = (value: unknown, fallback: number): number =>
	typeof value === "number" && Number.isFinite(value) ? value : fallback;

/** Load Policy.json, merging it over the defaults and validating the result. */
export const Load = (LandRoot: string): Policy => {
	const Path = join(LandRoot, "Policy.json");
	const Policy: Policy = structuredClone(DEFAULT_POLICY);
	if (!existsSync(Path)) {
		return Policy;
	}
	let Raw: unknown;
	try {
		Raw = JSON.parse(readFileSync(Path, "utf8"));
	} catch (Problem) {
		throw new Error(
			`Policy.json is not valid JSON: ${(Problem as Error).message}`,
		);
	}
	if (!isObject(Raw)) {
		throw new Error("Policy.json must be a JSON object");
	}
	for (const Key of Object.keys(Raw)) {
		if (!KNOWN_TOP_LEVEL.has(Key)) {
			throw new Error(`Policy.json has an unknown key: ${Key}`);
		}
	}
	if (Raw.mode !== undefined) {
		if (typeof Raw.mode !== "string" || !MODES.includes(Raw.mode as Mode)) {
			throw new Error(
				`Policy.json mode must be one of ${MODES.join(", ")}`,
			);
		}
		Policy.mode = Raw.mode as Mode;
	}
	if (isObject(Raw.scope)) {
		Policy.scope = {
			roots: asArray(Raw.scope.roots, Policy.scope.roots),
			extra: asArray(Raw.scope.extra, Policy.scope.extra),
			exclude: asArray(Raw.scope.exclude, Policy.scope.exclude),
		};
		if (Policy.scope.roots.length === 0) {
			throw new Error("Policy.json scope.roots must not be empty");
		}
	}
	if (isObject(Raw.dangerous)) {
		Policy.dangerous = {
			dependents: asBoolean(
				Raw.dangerous.dependents,
				Policy.dangerous.dependents,
			),
			allow: asArray(Raw.dangerous.allow, Policy.dangerous.allow),
			repos: asArray(Raw.dangerous.repos, Policy.dangerous.repos),
		};
	}
	if (isObject(Raw.cargo)) {
		Policy.cargo = {
			incompatible: asBoolean(
				Raw.cargo.incompatible,
				Policy.cargo.incompatible,
			),
			ignoreRustVersion: asBoolean(
				Raw.cargo.ignoreRustVersion,
				Policy.cargo.ignoreRustVersion,
			),
			expandVersions: asBoolean(
				Raw.cargo.expandVersions,
				Policy.cargo.expandVersions,
			),
			pinStyle: Raw.cargo.pinStyle === "caret" ? "caret" : "exact",
			reject: asArray(Raw.cargo.reject, Policy.cargo.reject),
			allow: asArray(Raw.cargo.allow, Policy.cargo.allow),
		};
	}
	if (isObject(Raw.npm)) {
		Policy.npm = {
			depGroups: asArray(Raw.npm.depGroups, Policy.npm.depGroups),
			concurrency: asNumber(Raw.npm.concurrency, Policy.npm.concurrency),
			target:
				typeof Raw.npm.target === "string"
					? Raw.npm.target
					: Policy.npm.target,
			reject: asArray(Raw.npm.reject, Policy.npm.reject),
			allow: asArray(Raw.npm.allow, Policy.npm.allow),
		};
	}
	if (isObject(Raw.python)) {
		Policy.python = {
			manager:
				Raw.python.manager === "uv" || Raw.python.manager === "pip"
					? Raw.python.manager
					: "none",
			reject: asArray(Raw.python.reject, Policy.python.reject),
			allow: asArray(Raw.python.allow, Policy.python.allow),
		};
	}
	if (isObject(Raw.verify)) {
		Policy.verify = {
			command:
				typeof Raw.verify.command === "string"
					? Raw.verify.command
					: "",
			timeout: asNumber(Raw.verify.timeout, Policy.verify.timeout),
		};
	}
	if (isObject(Raw.registry)) {
		const Effective = isObject(Raw.registry.effectiveLatest)
			? Object.fromEntries(
					Object.entries(Raw.registry.effectiveLatest).filter(
						(Pair): Pair is [string, string] =>
							typeof Pair[1] === "string",
					),
				)
			: Policy.registry.effectiveLatest;
		Policy.registry = {
			protoOrdinate:
				typeof Raw.registry.protoOrdinate === "string"
					? Raw.registry.protoOrdinate
					: Policy.registry.protoOrdinate,
			providers: asArray(
				Raw.registry.providers,
				Policy.registry.providers,
			),
			chain: asArray(Raw.registry.chain, Policy.registry.chain),
			effectiveLatest: Effective,
			fallback:
				typeof Raw.registry.fallback === "string"
					? Raw.registry.fallback
					: Policy.registry.fallback,
		};
	}
	return Policy;
};

/** CLI overrides are applied last, so a flag always wins over the file. */
export const Override = (
	Policy: Policy,
	Flags: { mode?: string; dangerous?: boolean },
): Policy => {
	if (Flags.mode !== undefined) {
		if (!MODES.includes(Flags.mode as Mode)) {
			throw new Error(`--mode must be one of ${MODES.join(", ")}`);
		}
		Policy.mode = Flags.mode as Mode;
	}
	if (Flags.dangerous === true) {
		Policy.dangerous.dependents = true;
	}
	return Policy;
};

/** May this mode rewrite a declared version at all? */
export const MayRewrite = (Policy: Policy): boolean => Policy.mode === "latest";

/** May this mode refresh lockfiles within declared ranges? */
export const MayRefreshLock = (Policy: Policy): boolean =>
	Policy.mode !== "outdated";

/** May this dependency be written? reject wins over allow; chain is separate. */
export const Permits = (
	Name: string,
	Allow: string[],
	Reject: string[],
): boolean => {
	if (Reject.includes(Name)) {
		return false;
	}
	if (Allow.length === 0) {
		return true;
	}
	return Allow.includes(Name);
};

/** A one-line summary of what the mode permits, for logs and `plan`. */
export const Describe = (Policy: Policy): string => {
	switch (Policy.mode) {
		case "defined":
			return "defined: manifests win - lock refresh only, no rewrites";
		case "outdated":
			return "outdated: committed tree wins - frozen install, no updates";
		case "latest":
			return Policy.dangerous.dependents
				? "latest: rewrite to latest, including Dependency/<Vendor>/Dependency/*"
				: "latest: rewrite to latest, outside Dependency/";
	}
};
