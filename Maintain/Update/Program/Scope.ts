/**
 * Maintain/Update/Program/Scope.ts - which manifests the update pass may see.
 *
 * Discovery is a query, not a list, so a new crate or package joins the pass
 * by existing. It is answered by git, not by a filesystem walk: this volume
 * takes ~50 s to stat 100k entries, while `git ls-files` answers one repo in
 * ~0.04 s. Each repo is asked for its tracked and untracked-but-not-ignored
 * files, which is exactly the set a maintainer may edit - build output and
 * node_modules are already excluded by .gitignore.
 *
 * The answer is bounded twice:
 *
 *   1. Policy.scope.exclude prunes by directory name at any depth.
 *   2. Dependency/ is pruned at the vendor boundary. Format.sh draws the
 *      same line for a different reason: `Dependency/<Vendor>/` is a wrapper
 *      this repo owns, while `Dependency/<Vendor>/Dependency/` is the
 *      vendored fork. Only dangerous.dependents lets discovery cross into the
 *      fork, and then only into it - never into the wrapper's other files.
 *
 * Submodules are separate repos, so discovery recurses through .gitmodules.
 * A plain walk remains as the fallback for a tree git does not manage.
 */

import { spawnSync } from "node:child_process";
import {
	existsSync,
	lstatSync,
	readdirSync,
	readFileSync,
	realpathSync,
} from "node:fs";
import { basename, join, relative, sep } from "node:path";

import type { Policy } from "./Policy.ts";

export type Kind = "cargo" | "npm" | "python";

export interface Manifest {
	/** Absolute path to the manifest file. */
	path: string;
	/** Directory that owns the manifest, absolute. */
	dir: string;
	/** Directory relative to Land/, with forward slashes. */
	scope: string;
	kind: Kind;
	/** True when the manifest lives inside the vendored fork tree. */
	dependent: boolean;
}

const MANIFEST_NAMES: Record<string, Kind> = {
	"Cargo.toml": "cargo",
	"package.json": "npm",
	"pyproject.toml": "python",
};

const toPosix = (Path: string): string => Path.split(sep).join("/");

/**
 * May discovery descend into this path? `Rel` is relative to Land/.
 *
 * Without dangerous.dependents, any segment named Dependency prunes the
 * branch. With it, discovery opens exactly the path to the fork root
 * (`Dependency/<Vendor>/Dependency/`) and closes everywhere else below a
 * vendor, so wrapper manifests are still never rewritten.
 */
export const Descend = (
	Rel: string,
	Exclude: string[],
	Dangerous: boolean,
	Repos: string[],
): boolean => {
	const Segments = Rel.split("/").filter(Boolean);
	const Name = Segments[Segments.length - 1];
	if (Exclude.includes(Name) && (!Dangerous || Name !== "Dependency")) {
		return false;
	}
	if (!Dangerous) {
		return !Segments.includes("Dependency");
	}
	if (Segments[0] !== "Dependency") {
		return !Segments.includes("Dependency");
	}
	// Dangerous: only the fork roots named in Policy.dangerous.repos are
	// entered, plus the path that leads to them. Microsoft's Editor tree is
	// a repo of its own and is never in that list.
	return Repos.some(
		(Repo) =>
			Rel === Repo ||
			Rel.startsWith(`${Repo}/`) ||
			Repo.startsWith(`${Rel}/`),
	);
};

const UnderRoots = (Rel: string, Roots: string[]): boolean =>
	Roots.some((Root) => {
		const Clean =
			Root === "." ? "" : Root.replace(/^\.\//, "").replace(/\/+$/, "");
		return Clean === "" || Rel === Clean || Rel.startsWith(`${Clean}/`);
	});

const Git = (Repo: string, Args: string[]): string[] => {
	const Result = spawnSync("git", ["-C", Repo, ...Args], {
		encoding: "utf8",
		maxBuffer: 64 * 1024 * 1024,
	});
	if (Result.status !== 0 || typeof Result.stdout !== "string") {
		return [];
	}
	return Result.stdout.split("\0").filter((Entry) => Entry.length > 0);
};

const IsRepo = (Dir: string): boolean => existsSync(join(Dir, ".git"));

const Submodules = (Dir: string): string[] => {
	const Path = join(Dir, ".gitmodules");
	if (!existsSync(Path)) {
		return [];
	}
	const Out: string[] = [];
	for (const Line of readFileSync(Path, "utf8").split("\n")) {
		const Match = /^\s*path\s*=\s*(.+?)\s*$/.exec(Line);
		if (Match !== null) {
			Out.push(Match[1]);
		}
	}
	return Out;
};

interface State {
	landRoot: string;
	policy: Policy;
	out: Manifest[];
	seen: Set<string>;
	repos: Set<string>;
}

const Push = (State: State, Rel: string, Kind: Kind) => {
	const Full = join(State.landRoot, Rel);
	const Dir = join(Full, "..");
	if (Kind === "python" && !existsSync(join(Dir, "requirements.txt"))) {
		// pyproject.toml is config for ruff here, not a dependency graph.
		return;
	}
	let Real: string;
	try {
		Real = realpathSync(Full);
	} catch {
		return;
	}
	if (State.seen.has(Real)) {
		return;
	}
	State.seen.add(Real);
	State.out.push({
		path: Full,
		dir: Dir,
		scope: Rel.includes("/") ? Rel.slice(0, Rel.lastIndexOf("/")) : ".",
		kind: Kind,
		dependent: Rel.startsWith("Dependency/"),
	});
};

const CollectGit = (
	State: State,
	Repo: string,
	RepoRel: string,
	Depth: number,
) => {
	if (Depth > 8 || !IsRepo(Repo) || State.repos.has(Repo)) {
		return;
	}
	State.repos.add(Repo);
	for (const File of Git(Repo, [
		"ls-files",
		"-z",
		"--cached",
		"--others",
		"--exclude-standard",
	])) {
		const Rel = RepoRel.length > 0 ? `${RepoRel}/${File}` : File;
		if (
			!UnderRoots(
				Rel,
				State.policy.scope.roots.concat(State.policy.scope.extra),
			)
		) {
			continue;
		}
		if (
			!Descend(
				Rel,
				State.policy.scope.exclude,
				State.policy.dangerous.dependents,
				State.policy.dangerous.repos,
			)
		) {
			continue;
		}
		const Kind = MANIFEST_NAMES[basename(File)];
		if (Kind !== undefined) {
			Push(State, Rel, Kind);
		}
	}
	for (const Sub of Submodules(Repo)) {
		const SubRel = RepoRel.length > 0 ? `${RepoRel}/${Sub}` : Sub;
		if (
			!Descend(
				SubRel,
				State.policy.scope.exclude,
				State.policy.dangerous.dependents,
				State.policy.dangerous.repos,
			)
		) {
			continue;
		}
		CollectGit(State, join(State.landRoot, SubRel), SubRel, Depth + 1);
	}
};

const Walk = (
	State: State,
	Dir: string,
	Depth: number,
	Visited: Set<string>,
) => {
	if (Depth > 24) {
		return;
	}
	let Entries: string[];
	try {
		Entries = readdirSync(Dir).sort();
	} catch {
		return;
	}
	for (const Name of Entries) {
		const Full = join(Dir, Name);
		const Rel = toPosix(relative(State.landRoot, Full));
		let Stats;
		try {
			Stats = lstatSync(Full);
		} catch {
			continue;
		}
		if (Stats.isSymbolicLink()) {
			// A vendored tree links to itself; following it is a loop.
			continue;
		}
		if (Stats.isDirectory()) {
			if (Name === ".git" || Name === "node_modules") {
				continue;
			}
			if (
				!Descend(
					Rel,
					State.policy.scope.exclude,
					State.policy.dangerous.dependents,
					State.policy.dangerous.repos,
				)
			) {
				continue;
			}
			let Real: string;
			try {
				Real = realpathSync(Full);
			} catch {
				Real = Full;
			}
			if (Visited.has(Real)) {
				continue;
			}
			Visited.add(Real);
			Walk(State, Full, Depth + 1, Visited);
			continue;
		}
		const Kind = MANIFEST_NAMES[Name];
		if (Kind !== undefined) {
			Push(State, Rel, Kind);
		}
	}
};

/** Every manifest the policy allows the pass to touch, sorted by path. */
export const Discover = (LandRoot: string, Policy: Policy): Manifest[] => {
	const State: State = {
		landRoot: LandRoot,
		policy: Policy,
		out: [],
		seen: new Set<string>(),
		repos: new Set<string>(),
	};
	const Roots = [...Policy.scope.roots, ...Policy.scope.extra];
	for (const Root of Roots) {
		const Full = join(LandRoot, Root);
		if (!existsSync(Full)) {
			continue;
		}
		const Rel =
			Root === "." ? "" : Root.replace(/^\.\//, "").replace(/\/+$/, "");
		if (IsRepo(Full)) {
			CollectGit(State, Full, Rel, 0);
		} else {
			Walk(State, Full, 0, new Set<string>());
		}
	}
	return State.out.sort((A, B) => A.path.localeCompare(B.path));
};

/** Group by ecosystem, which is how the update passes are executed. */
export const ByKind = (Manifests: Manifest[]): Record<Kind, Manifest[]> => ({
	cargo: Manifests.filter((Manifest) => Manifest.kind === "cargo"),
	npm: Manifests.filter((Manifest) => Manifest.kind === "npm"),
	python: Manifests.filter((Manifest) => Manifest.kind === "python"),
});
