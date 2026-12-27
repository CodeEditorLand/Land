#!/usr/bin/env node
/**
 * Bound Cargo's per-feature-set incremental sessions.
 *
 *   node Script/Prune-CargoIncremental.mjs            # dry run, keep 1 per crate
 *   node Script/Prune-CargoIncremental.mjs --apply    # delete the stale sessions
 *   node Script/Prune-CargoIncremental.mjs --keep 2 --apply
 *
 * Why this exists: Cargo keys `target/<profile>/incremental/<crate>-<hash>-
 * <mode>` by the unit's feature/metadata hash, and never garbage-collects the
 * sessions of other hashes. Land's 96-profile matrix builds ~40 distinct
 * feature sets, and one `LibraryMountain-*` session is ~3.6-4.7 GiB. Measured
 * on 2026-12-27: `Target/debug/incremental` was 46.2 GiB across 661 sessions,
 * with six stale `LibraryMountain-*` sessions alone at 23.7 GiB.
 *
 * Safety:
 * - dry run by default; nothing is removed without `--apply`;
 * - refuses while cargo/rustc/Maintain/Rest processes are running unless
 *   `--force` is passed (a live build owns its sessions);
 * - only `incremental/` sessions are touched. `build/` variant artifacts and
 *   `.turbo` are left alone (Cargo reuses the former; turbo bounds the latter
 *   with `cacheMaxSize`/`cacheMaxAge`).
 *
 * Run it between matrix profiles or after a matrix wave, e.g.:
 *   node Script/Prune-CargoIncremental.mjs --apply
 */
import { existsSync, readdirSync, rmSync, statSync } from "node:fs";
import { execFileSync } from "node:child_process";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const RepoRoot = join(dirname(fileURLToPath(import.meta.url)), "..");
const Args = process.argv.slice(2);

const Flag = (Name) => Args.includes(Name);
const Option = (Name, Fallback) => {
	const Index = Args.indexOf(Name);
	return Index >= 0 && Index + 1 < Args.length ? Args[Index + 1] : Fallback;
};

const Apply = Flag("--apply");
const Force = Flag("--force");
const Keep = Math.max(1, Number.parseInt(Option("--keep", "1"), 10) || 1);
const TargetDir = resolve(RepoRoot, Option("--target-dir", "Target"));

if (!existsSync(TargetDir)) {
	console.error(`Target directory not found: ${TargetDir}`);
	process.exit(1);
}

const ActiveProcesses = () => {
	try {
		if (process.platform === "win32") {
			const Output = execFileSync("tasklist", ["/FO", "CSV", "/NH"], {
				encoding: "utf8",
				windowsHide: true,
			});
			const Watched = new Set([
				"cargo.exe",
				"rustc.exe",
				"maintain.exe",
				"rest.exe",
			]);
			return Output
				.split(/\r?\n/)
				.map((Line) => /^"([^"]+)"/.exec(Line)?.[1]?.toLowerCase() ?? "")
				.filter((Name) => Watched.has(Name));
		}
		const Output = execFileSync("ps", ["-A", "-o", "comm="], {
			encoding: "utf8",
		});
		const Watched = new Set(["cargo", "rustc", "Maintain", "Rest"]);
		return Output
			.split(/\r?\n/)
			.map((Line) => Line.trim().split("/").pop())
			.filter((Name) => Watched.has(Name));
	} catch {
		return [];
	}
};

const Active = ActiveProcesses();
if (Active.length > 0 && !Force) {
	console.error(
		`Refusing to prune while build processes are running (${[...new Set(Active)].join(", ")}). ` +
			"Wait for the build to finish, or pass --force if you are sure.",
	);
	process.exit(2);
}

const DirBytes = (Path) => {
	let Total = 0;
	const Stack = [Path];
	while (Stack.length > 0) {
		const Current = Stack.pop();
		let Entries;
		try {
			Entries = readdirSync(Current, { withFileTypes: true });
		} catch {
			continue;
		}
		for (const Entry of Entries) {
			const Full = join(Current, Entry.name);
			if (Entry.isDirectory()) Stack.push(Full);
			else {
				try {
					Total += statSync(Full).size;
				} catch {
					/* vanished */
				}
			}
		}
	}
	return Total;
};

const MiB = (Bytes) => (Bytes / 1024 / 1024).toFixed(1);
const SessionPattern = /^(.*)-([0-9a-z]{8,})-([a-z0-9_]+)$/;

const Profiles = readdirSync(TargetDir, { withFileTypes: true })
	.filter(
		(Entry) =>
			Entry.isDirectory() && existsSync(join(TargetDir, Entry.name, "incremental")),
	)
	.map((Entry) => Entry.name);

if (Profiles.length === 0) {
	console.log(`No <profile>/incremental directories under ${TargetDir}`);
	process.exit(0);
}

let Reclaimable = 0;
let Removed = 0;
const Mode = Apply ? "PRUNE" : "DRY-RUN";

for (const Profile of Profiles) {
	const Incremental = join(TargetDir, Profile, "incremental");
	const Groups = new Map();
	for (const Entry of readdirSync(Incremental, { withFileTypes: true })) {
		if (!Entry.isDirectory()) continue;
		const Full = join(Incremental, Entry.name);
		const Match = SessionPattern.exec(Entry.name);
		const Crate = Match ? Match[1] : Entry.name;
		const ModeName = Match ? Match[3] : "?";
		let Mtime = 0;
		try {
			Mtime = statSync(Full).mtimeMs;
		} catch {
			continue;
		}
		if (!Groups.has(Crate)) Groups.set(Crate, []);
		Groups.get(Crate).push({ Full, Name: Entry.name, Mtime, ModeName });
	}

	const Candidates = [];
	for (const [Crate, Sessions] of Groups) {
		Sessions.sort((Left, Right) => Right.Mtime - Left.Mtime);
		for (const Session of Sessions.slice(Keep)) {
			const Bytes = DirBytes(Session.Full);
			Candidates.push({ ...Session, Crate, Bytes });
		}
	}

	if (Candidates.length === 0) continue;
	Candidates.sort((Left, Right) => Right.Bytes - Left.Bytes);
	const ProfileBytes = Candidates.reduce((Sum, Item) => Sum + Item.Bytes, 0);
	Reclaimable += ProfileBytes;
	console.log(
		`\n[${Mode}] ${Profile}/incremental: ${Candidates.length} stale session(s), ${MiB(ProfileBytes)} MiB reclaimable (keep newest ${Keep} per crate)`,
	);
	for (const Item of Candidates.slice(0, 12)) {
		console.log(
			`  ${MiB(Item.Bytes).padStart(8)} MiB  ${Item.Crate}  ${Item.Name}  (${Item.ModeName})`,
		);
		if (Apply) {
			try {
				rmSync(Item.Full, { recursive: true, force: true });
				Removed += 1;
			} catch (Error) {
				console.error(`  failed to remove ${Item.Full}: ${Error}`);
			}
		}
	}
	if (Candidates.length > 12) {
		console.log(`  ... and ${Candidates.length - 12} more`);
	}
}

console.log(
	`\n${Mode}: ${MiB(Reclaimable)} MiB reclaimable across ${Profiles.join(", ")}` +
		(Apply ? `; removed ${Removed} session(s)` : "; pass --apply to delete"),
);
