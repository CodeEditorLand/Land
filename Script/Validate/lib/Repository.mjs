/**
 * # Script/Validate/lib/Repository: read-only repository helpers
 *
 * Path walking, text/JSON reading, hashing and line lookup. No validator
 * writes outside `Script/Validate/Golden` and `Script/Validate/Baseline`.
 */
import { createHash } from "node:crypto";
import {
	existsSync,
	readdirSync,
	readFileSync,
	statSync,
	writeFileSync,
} from "node:fs";
import { dirname, join, relative, resolve, sep } from "node:path";
import { fileURLToPath } from "node:url";

/** Absolute repository root derived from this module's location. */
export const RepoRoot = resolve(
	dirname(fileURLToPath(import.meta.url)),
	"..",
	"..",
	"..",
);

/** Directory names never descended into unless a caller overrides them. */
export const DefaultIgnoreDirs = [
	"Target",
	"node_modules",
	".git",
	".turbo",
	".astro",
	"dist",
	"coverage",
];

/** Convert a native path to forward slashes. */
export function ToPosix(Value) {
	return Value.split(sep).join("/");
}

/** Path relative to `Root` in forward-slash form. */
export function RelativeTo(Root, Path) {
	return ToPosix(relative(Root, Path));
}

export function Exists(Path) {
	try {
		return existsSync(Path);
	} catch {
		return false;
	}
}

export function IsFile(Path) {
	try {
		return statSync(Path).isFile();
	} catch {
		return false;
	}
}

export function IsDirectory(Path) {
	try {
		return statSync(Path).isDirectory();
	} catch {
		return false;
	}
}

export function ReadText(Path) {
	return readFileSync(Path, "utf8").replace(/^\uFEFF/, "");
}

/**
 * Parse a strict JSON file. Returns `{ Ok, Value }` or `{ Ok: false, Error }`;
 * never throws so one malformed manifest cannot hide the rest.
 */
export function ReadJson(Path) {
	try {
		return { Ok: true, Value: JSON.parse(ReadText(Path)) };
	} catch (Cause) {
		return {
			Error: Cause instanceof Error ? Cause.message : String(Cause),
			Ok: false,
		};
	}
}

/** SHA-256 hex digest of a file's bytes. */
export function Sha256(Path) {
	return createHash("sha256").update(readFileSync(Path)).digest("hex");
}

/** Sorted directory entries, or `[]` when the directory is absent. */
export function ListDirectory(Directory) {
	try {
		return readdirSync(Directory, { withFileTypes: true }).sort((A, B) =>
			A.name.localeCompare(B.name),
		);
	} catch {
		return [];
	}
}

/**
 * Recursively list files under `Start` in sorted order.
 *
 * @param {string} Start absolute directory.
 * @param {{
 *   Extensions?: string[],
 *   IgnoreDirs?: string[],
 *   IgnoreFile?: (Name: string, RelativePath: string) => boolean,
 *   MaxBytes?: number,
 * }} [Options]
 * @returns {string[]} absolute file paths.
 */
export function WalkFiles(Start, Options = {}) {
	const {
		Extensions = null,
		IgnoreDirs = DefaultIgnoreDirs,
		IgnoreFile = null,
		MaxBytes = Infinity,
	} = Options;
	const Ignored = new Set(IgnoreDirs);
	const Found = [];

	const Visit = (Directory, RelativeDirectory) => {
		for (const Entry of ListDirectory(Directory)) {
			const Full = join(Directory, Entry.name);
			const RelativePath = RelativeDirectory
				? `${RelativeDirectory}/${Entry.name}`
				: Entry.name;

			if (Entry.isDirectory()) {
				if (Ignored.has(Entry.name)) continue;

				Visit(Full, RelativePath);
				continue;
			}

			if (!Entry.isFile()) continue;

			if (
				Extensions &&
				!Extensions.some((Extension) => Entry.name.endsWith(Extension))
			) {
				continue;
			}

			if (IgnoreFile && IgnoreFile(Entry.name, RelativePath)) continue;

			if (MaxBytes !== Infinity) {
				try {
					if (statSync(Full).size > MaxBytes) continue;
				} catch {
					continue;
				}
			}

			Found.push(Full);
		}
	};

	if (IsDirectory(Start)) Visit(Start, "");

	return Found;
}

/** 1-based line number of a character offset in `Text`. */
export function LineAt(Text, Offset) {
	let Line = 1;

	for (let Index = 0; Index < Offset && Index < Text.length; Index++) {
		if (Text.charCodeAt(Index) === 10) Line++;
	}

	return Line;
}

/** Write deterministic, tab-indented JSON with a trailing newline. */
export function WriteJson(Path, Value) {
	writeFileSync(Path, `${JSON.stringify(Value, null, "\t")}\n`, "utf8");
}

/** Compare two string collections; returns sorted missing/extra lists. */
export function DiffSets(Expected, Actual) {
	const ExpectedSet = new Set(Expected);
	const ActualSet = new Set(Actual);

	return {
		Extra: [...ActualSet].filter((Each) => !ExpectedSet.has(Each)).sort(),
		Missing: [...ExpectedSet]
			.filter((Each) => !ActualSet.has(Each))
			.sort(),
	};
}

/** Group array items into a Map keyed by `KeyOf`. */
export function GroupBy(Items, KeyOf) {
	const Groups = new Map();

	for (const Item of Items) {
		const Key = KeyOf(Item);

		if (!Groups.has(Key)) Groups.set(Key, []);

		Groups.get(Key).push(Item);
	}

	return Groups;
}

/** First `Limit` items of an array (for bounded report samples). */
export function Head(Items, Limit = 8) {
	return Items.slice(0, Limit);
}

/** Render a bounded sample list for report details. */
export function Sample(Items, Limit = 8) {
	const Shown = Head(Items, Limit).join("; ");

	return Items.length > Limit ? `${Shown}; … (+${Items.length - Limit} more)` : Shown;
}
