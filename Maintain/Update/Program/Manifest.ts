/**
 * Maintain/Update/Program/Manifest.ts - read and rewrite declared versions.
 *
 * Two formats, one rule: a write touches the version string and nothing
 * else. Cargo.toml is edited line by line so comments, ordering and
 * formatting survive; package.json is parsed and re-serialised with tabs,
 * which is the form prettier-plugin-packagejson already produces here.
 *
 * Anything the editor cannot prove it understands is reported, not guessed
 * at: a multi-line inline table, a workspace-inherited dependency, a version
 * behind a non-semver specifier. Those entries are skipped by the writer and
 * named in the plan, so a "nothing changed" result never hides an entry the
 * pass could not see.
 */

import { readFileSync, writeFileSync } from "node:fs";

export interface CargoEntry {
	name: string;
	section: string;
	version: string | null;
	exact: boolean;
	line: number;
	multiline: boolean;
}

export interface CargoManifest {
	path: string;
	lines: string[];
	entries: CargoEntry[];
}

export interface NpmManifest {
	path: string;
	text: string;
	data: Record<string, unknown>;
}

const CARGO_SECTIONS = new Set([
	"workspace.dependencies",
	"dependencies",
	"dev-dependencies",
	"build-dependencies",
	"patch.crates-io",
]);

const isDependencySection = (Section: string): boolean =>
	CARGO_SECTIONS.has(Section) ||
	Section.startsWith("target.") ||
	Section.endsWith(".dependencies") ||
	Section.endsWith(".dev-dependencies") ||
	Section.endsWith(".build-dependencies");

const ENTRY = /^([A-Za-z0-9_.\-]+)\s*=\s*(.*)$/;

export const ReadCargo = (Path: string): CargoManifest => {
	const Text = readFileSync(Path, "utf8");
	const Lines = Text.split("\n");
	const Entries: CargoEntry[] = [];
	let Section = "";
	Lines.forEach((Line, Index) => {
		const Trimmed = Line.trim();
		const Header = /^\[([^\]]+)\]$/.exec(Trimmed);
		if (Header !== null) {
			Section = Header[1].trim();
			return;
		}
		if (!isDependencySection(Section) || Trimmed.startsWith("#")) {
			return;
		}
		const Match = ENTRY.exec(Trimmed);
		if (Match === null) {
			return;
		}
		const Name = Match[1];
		const Rest = Match[2];
		if (Rest.startsWith('"')) {
			const Quoted = /^"([^"]*)"/.exec(Rest);
			if (Quoted === null) {
				return;
			}
			const Version = Quoted[1];
			Entries.push({
				name: Name,
				section: Section,
				version: Version,
				exact: Version.startsWith("="),
				line: Index,
				multiline: false,
			});
			return;
		}
		if (!Rest.startsWith("{")) {
			return;
		}
		const Balanced = Rest.includes("}");
		const VersionMatch = /version\s*=\s*"([^"]*)"/.exec(Rest);
		if (VersionMatch === null) {
			return;
		}
		const Version = VersionMatch[1];
		Entries.push({
			name: Name,
			section: Section,
			version: Version,
			exact: Version.startsWith("="),
			line: Index,
			multiline: !Balanced,
		});
	});
	return { path: Path, lines: Lines, entries: Entries };
};

/**
 * Write one version into one entry. Returns false when the entry cannot be
 * edited safely - no version key, or the version sits on a continuation line
 * of a multi-line table. A multi-line table whose version is on its own first
 * line (every Tauri entry here) is edited normally: only that line changes.
 */
export const SetCargoVersion = (
	Manifest: CargoManifest,
	Entry: CargoEntry,
	Version: string,
	Exact: boolean,
): boolean => {
	if (Entry.version === null) {
		return false;
	}
	const Desired = Exact || Entry.exact ? `=${Version}` : Version;
	const Line = Manifest.lines[Entry.line];
	const Current = `"${Entry.version}"`;
	if (!Line.includes(Current)) {
		return false;
	}
	Manifest.lines[Entry.line] = Line.replace(Current, `"${Desired}"`);
	return true;
};

export const WriteCargo = (
	Manifest: CargoManifest,
	Original: string,
): boolean => {
	const Next = Manifest.lines.join("\n");
	if (Next === Original) {
		return false;
	}
	writeFileSync(Manifest.path, Next);
	return true;
};

export const ReadNpm = (Path: string): NpmManifest | null => {
	const Text = readFileSync(Path, "utf8");
	try {
		return {
			path: Path,
			text: Text,
			data: JSON.parse(Text) as Record<string, unknown>,
		};
	} catch {
		return null;
	}
};

export const NPM_GROUPS = [
	"dependencies",
	"devDependencies",
	"optionalDependencies",
	"peerDependencies",
] as const;

export type NpmGroup = (typeof NPM_GROUPS)[number];

/** Every declared dependency of one package, flattened. */
export const NpmEntries = (
	Manifest: NpmManifest,
): { group: NpmGroup; name: string; version: string }[] => {
	const Out: { group: NpmGroup; name: string; version: string }[] = [];
	for (const Group of NPM_GROUPS) {
		const Block = Manifest.data[Group];
		if (typeof Block !== "object" || Block === null) {
			continue;
		}
		for (const [Name, Version] of Object.entries(
			Block as Record<string, unknown>,
		)) {
			if (typeof Version === "string") {
				Out.push({ group: Group, name: Name, version: Version });
			}
		}
	}
	return Out;
};

export const SetNpmVersion = (
	Manifest: NpmManifest,
	Group: NpmGroup,
	Name: string,
	Version: string,
): boolean => {
	const Block = Manifest.data[Group];
	if (typeof Block !== "object" || Block === null) {
		return false;
	}
	const Record_ = Block as Record<string, string>;
	if (!(Name in Record_)) {
		return false;
	}
	Record_[Name] = Version;
	return true;
};

export const WriteNpm = (Manifest: NpmManifest): boolean => {
	const Next = `${JSON.stringify(Manifest.data, null, "\t")}\n`;
	if (Next === Manifest.text) {
		return false;
	}
	writeFileSync(Manifest.path, Next);
	return true;
};

/** `1.2.3`, `=1.2.3` and `^1.2.3` all yield `1.2.3`; ranges and tags yield null. */
export const Bare = (Version: string): string | null => {
	const Match = /^[=~^]?v?(\d+\.\d+\.\d+(?:-[0-9A-Za-z.\-]+)?)$/.exec(
		Version.trim(),
	);
	return Match === null ? null : Match[1];
};
