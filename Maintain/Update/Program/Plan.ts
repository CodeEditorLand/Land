/**
 * Maintain/Update/Program/Plan.ts - decide, before anything moves.
 *
 * The plan is a pure function of the policy, the registry and the manifests.
 * It answers three questions without touching disk:
 *
 *   1. What does the availability layer get to do? (one command per
 *      ecosystem, never per crate)
 *   2. What does Land write itself? (chain pins, and version expansion)
 *   3. What is refused, and why?
 *
 * The third answer is the point. A run that reports "nothing changed"
 * because it silently skipped a multi-line table, or a vendored fork, is
 * worse than a run that fails.
 */

import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";

import { Bare, NpmEntries, ReadCargo, ReadNpm } from "./Manifest.ts";
import {
	MayRefreshLock,
	MayRewrite,
	Permits,
	type Ecosystem,
	type Policy,
} from "./Policy.ts";
import { Governed, IsChain, type Registry } from "./Registry.ts";
import { ByKind, type Manifest } from "./Scope.ts";

export type Intent = "update" | "pin" | "install";

export interface Action {
	kind: "command" | "write";
	ecosystem: Ecosystem;
	label: string;
	command?: string;
	args?: string[];
	cwd?: string;
	file?: string;
	section?: string;
	name?: string;
	from?: string;
	to?: string;
	exact?: boolean;
}

export interface Refusal {
	file: string;
	name: string;
	reason: string;
}

export interface Note {
	text: string;
}

export interface Plan {
	mode: string;
	summary: string;
	actions: Action[];
	refusals: Refusal[];
	notes: Note[];
}

/** `[[package]]` name/version pairs from Cargo.lock - what actually resolved. */
export const ReadLock = (LandRoot: string): Map<string, string> => {
	const Path = join(LandRoot, "Cargo.lock");
	const Out = new Map<string, string>();
	if (!existsSync(Path)) {
		return Out;
	}
	let Name = "";
	for (const Line of readFileSync(Path, "utf8").split("\n")) {
		const Trimmed = Line.trim();
		if (Trimmed.startsWith("name = ")) {
			Name = Trimmed.slice(8, -1);
			continue;
		}
		if (Trimmed.startsWith("version = ") && Name.length > 0) {
			const Version = Trimmed.slice(11, -1);
			const Previous = Out.get(Name);
			if (Previous === undefined || Compare(Version, Previous) > 0) {
				Out.set(Name, Version);
			}
			Name = "";
		}
	}
	return Out;
};

/** Numeric semver comparison, enough for lock dedup and expansion. */
export const Compare = (A: string, B: string): number => {
	const Split = (Value: string): number[] =>
		Value.split(/[.\-+]/)
			.slice(0, 3)
			.map((Part) => Number.parseInt(Part, 10) || 0);
	const Left = Split(A);
	const Right = Split(B);
	for (let Index = 0; Index < 3; Index += 1) {
		if (Left[Index] !== Right[Index]) {
			return Left[Index] - Right[Index];
		}
	}
	return 0;
};

/** `1` or `1.2` is a range the manifest never finished declaring. */
const NeedsExpansion = (Version: string): boolean =>
	!["=", "<", ">", "^", "~", "*"].some((Prefix) =>
		Version.startsWith(Prefix),
	) && Version.split(".").length < 3;

const SafeText = (Path: string): string | null => {
	try {
		return readFileSync(Path, "utf8");
	} catch {
		return null;
	}
};

/** A Cargo.toml that owns a workspace runs the cargo commands for all of them. */
const WorkspaceRoots = (Manifests: Manifest[]): Manifest[] =>
	Manifests.filter((Manifest) => {
		const Text = SafeText(Manifest.path);
		return Text !== null && /^\[workspace\]$/m.test(Text);
	});

/**
 * Everything Cargo-related that Land writes itself.
 *
 * `Write` is false in the modes where the manifest wins: the same entries are
 * then reported as pending notes instead of edits, so `plan` still shows what
 * `Update.sh pin` would do.
 */
const CargoWrites = (
	Policy: Policy,
	Registry: Registry,
	Manifests: Manifest[],
	Lock: Map<string, string>,
	Write: boolean,
	Out: Plan,
) => {
	for (const Manifest of Manifests) {
		if (SafeText(Manifest.path) === null) {
			Out.refusals.push({
				file: Manifest.path,
				name: "*",
				reason: "manifest disappeared between discovery and plan",
			});
			continue;
		}
		const Cargo = ReadCargo(Manifest.path);
		for (const Entry of Cargo.entries) {
			if (Entry.version === null) {
				continue;
			}
			if (Manifest.dependent && !Policy.dangerous.dependents) {
				Out.refusals.push({
					file: Manifest.path,
					name: Entry.name,
					reason: "inside Dependency/<Vendor>/Dependency/* - needs dangerous.dependents",
				});
				continue;
			}
			const Chain = IsChain(Registry, Entry.name);
			const Declared = Bare(Entry.version);
			if (IsChain(Registry, Entry.name)) {
				const Target = Governed(Registry, Entry.name);
				if (Target === undefined) {
					Out.notes.push({
						text: `${Entry.name}: chain dependency with no effectiveLatest - manifest value stands`,
					});
					continue;
				}
				if (Declared === Target) {
					continue;
				}
				if (Write) {
					const Exact = Policy.cargo.pinStyle === "exact";
					Out.actions.push({
						kind: "write",
						ecosystem: "cargo",
						label: `${Entry.name} ${Entry.version} -> ${Exact ? "=" : ""}${Target} (registry)`,
						file: Manifest.path,
						section: Entry.section,
						name: Entry.name,
						from: Entry.version,
						to: Target,
						exact: Exact,
					});
				} else {
					Out.notes.push({
						text: `${Entry.name} ${Entry.version} -> ${Policy.cargo.pinStyle === "exact" ? "=" : ""}${Target} pending (Update.sh pin)`,
					});
				}
				continue;
			}
			if (!Permits(Entry.name, Policy.cargo.allow, Policy.cargo.reject)) {
				Out.refusals.push({
					file: Manifest.path,
					name: Entry.name,
					reason: "rejected by Policy.cargo.reject",
				});
				if (Write && Policy.mode === "latest") {
					// `cargo upgrade` has no exclude flag: policy wins by
					// putting the declared version back after it runs.
					Out.actions.push({
						kind: "write",
						ecosystem: "cargo",
						label: `${Entry.name} ${Entry.version} (restore rejected)`,
						file: Manifest.path,
						section: Entry.section,
						name: Entry.name,
						from: Entry.version,
						to: Declared ?? Entry.version,
						exact: Entry.exact,
					});
				}
				continue;
			}
			if (
				!Write ||
				!Policy.cargo.expandVersions ||
				!NeedsExpansion(Entry.version)
			) {
				continue;
			}
			const Resolved = Lock.get(Entry.name);
			if (Resolved === undefined || Declared === Resolved) {
				continue;
			}
			Out.actions.push({
				kind: "write",
				ecosystem: "cargo",
				label: `${Entry.name} ${Entry.version} -> ${Resolved} (expand)`,
				file: Manifest.path,
				section: Entry.section,
				name: Entry.name,
				from: Entry.version,
				to: Resolved,
				exact: false,
			});
		}
	}
};

const NpmWrites = (Policy: Policy, Manifests: Manifest[], Out: Plan) => {
	for (const Manifest of Manifests) {
		if (Manifest.dependent && !Policy.dangerous.dependents) {
			Out.refusals.push({
				file: Manifest.path,
				name: "*",
				reason: "inside Dependency/<Vendor>/Dependency/* - needs dangerous.dependents",
			});
			continue;
		}
		const Package = ReadNpm(Manifest.path);
		if (Package === null) {
			// The command pass already reports an unparseable manifest.
			continue;
		}
		for (const Entry of NpmEntries(Package)) {
			if (!Permits(Entry.name, Policy.npm.allow, Policy.npm.reject)) {
				Out.refusals.push({
					file: Manifest.path,
					name: Entry.name,
					reason: "rejected by Policy.npm.reject",
				});
			}
		}
	}
};

const NpmCommand = (Policy: Policy, Manifest: Manifest): Action => {
	const Reject = Policy.npm.reject.join(",");
	const Args = [
		"-u",
		"--packageFile",
		Manifest.path,
		"--dep",
		Policy.npm.depGroups.join(","),
		"--concurrency",
		String(Policy.npm.concurrency),
		"--target",
		Policy.npm.target,
		"--color",
	];
	if (Reject.length > 0) {
		Args.push("--reject", Reject);
	}
	return {
		kind: "command",
		ecosystem: "npm",
		label: `ncu ${Manifest.scope}`,
		command: "ncu",
		args: Args,
		cwd: Manifest.dir,
	};
};

/** Build the plan. Pure: no writes, no commands, no network. */
export const Build = (
	LandRoot: string,
	Policy: Policy,
	Registry: Registry,
	Manifests: Manifest[],
	Intent: Intent,
): Plan => {
	const Out: Plan = {
		mode: Policy.mode,
		summary: "",
		actions: [],
		refusals: [],
		notes: [],
	};
	const Groups = ByKind(Manifests);
	const Lock = ReadLock(LandRoot);

	if (Intent === "install") {
		const Frozen = Policy.mode === "outdated";
		Out.actions.push({
			kind: "command",
			ecosystem: "npm",
			label: Frozen ? "pnpm install --frozen-lockfile" : "pnpm install",
			command: "pnpm",
			args: Frozen ? ["install", "--frozen-lockfile"] : ["install"],
			cwd: LandRoot,
		});
		if (Groups.cargo.length > 0) {
			Out.actions.push({
				kind: "command",
				ecosystem: "cargo",
				label: Frozen ? "cargo fetch --locked" : "cargo fetch",
				command: "cargo",
				args: Frozen ? ["fetch", "--locked"] : ["fetch"],
				cwd: LandRoot,
			});
		}
		Out.summary = Frozen
			? "install the committed tree exactly (frozen lockfiles, vendored Dependency)"
			: "install what the manifests declare";
		return Out;
	}

	if (Intent === "pin") {
		CargoWrites(Policy, Registry, Groups.cargo, Lock, true, Out);
		Out.summary =
			"write registry-governed pins and expand unfinished ranges";
		return Out;
	}

	// update
	if (Policy.mode === "outdated") {
		Out.summary = "outdated: committed tree wins - nothing is updated";
		Out.notes.push({
			text: "mode outdated: run `sh Maintain/Update.sh install` for a frozen first install",
		});
		return Out;
	}

	if (Policy.mode === "latest" && MayRewrite(Policy)) {
		for (const Root of WorkspaceRoots(Groups.cargo)) {
			const Args = ["upgrade"];
			if (Policy.cargo.incompatible) {
				Args.push("--incompatible");
			}
			if (Policy.cargo.ignoreRustVersion) {
				Args.push("--ignore-rust-version");
			}
			// cargo upgrade takes one `--exclude` pair per crate; the comma
			// form is silently ignored. The restore writes below are the
			// belt to this braces - they also cover a cargo-edit that
			// predates the flag.
			for (const Name of Policy.cargo.reject) {
				Args.push("--exclude", Name);
			}
			Out.actions.push({
				kind: "command",
				ecosystem: "cargo",
				label: `cargo ${Args.join(" ")}`,
				command: "cargo",
				args: Args,
				cwd: Root.dir,
			});
			// `cargo upgrade` rewrites Cargo.toml only. Without this the
			// lockfile stays stale and a --locked build fails.
			Out.actions.push({
				kind: "command",
				ecosystem: "cargo",
				label: "cargo update (lockfile)",
				command: "cargo",
				args: ["update"],
				cwd: Root.dir,
			});
		}
		for (const Manifest of Groups.npm) {
			if (Manifest.dependent && !Policy.dangerous.dependents) {
				continue;
			}
			if (ReadNpm(Manifest.path) === null) {
				Out.refusals.push({
					file: Manifest.path,
					name: "*",
					reason: "not parseable as JSON - ncu skipped",
				});
				continue;
			}
			Out.actions.push(NpmCommand(Policy, Manifest));
		}
	} else if (MayRefreshLock(Policy)) {
		for (const Root of WorkspaceRoots(Groups.cargo)) {
			Out.actions.push({
				kind: "command",
				ecosystem: "cargo",
				label: "cargo update (within declared ranges)",
				command: "cargo",
				args: ["update"],
				cwd: Root.dir,
			});
		}
	}

	const Write = Policy.mode === "latest" && MayRewrite(Policy);
	CargoWrites(Policy, Registry, Groups.cargo, Lock, Write, Out);
	if (Write) {
		NpmWrites(Policy, Groups.npm, Out);
	} else {
		Out.notes.push({
			text: "mode defined: npm is untouched - `--mode latest` is the only path to a rewrite",
		});
	}

	if (Policy.python.manager === "uv") {
		Out.actions.push({
			kind: "command",
			ecosystem: "python",
			label: "uv lock --upgrade",
			command: "uv",
			args: ["lock", "--upgrade"],
			cwd: LandRoot,
		});
	} else if (Groups.python.length > 0) {
		Out.notes.push({
			text: "python: requirements.txt has no lockfile - report only (set Policy.python.manager)",
		});
	}

	if (Policy.mode === "latest" && Policy.verify.command.length > 0) {
		Out.actions.push({
			kind: "command",
			ecosystem: "npm",
			label: `verify: ${Policy.verify.command}`,
			command: "/bin/sh",
			args: ["-c", Policy.verify.command],
			cwd: LandRoot,
		});
	}

	Out.summary =
		Policy.mode === "latest"
			? `latest: ${Out.actions.length} action(s), ${Out.refusals.length} refusal(s)`
			: `defined: ${Out.actions.length} action(s), ${Out.refusals.length} refusal(s)`;
	return Out;
};
