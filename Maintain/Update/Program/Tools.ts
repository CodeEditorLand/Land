/**
 * Maintain/Update/Program/Tools.ts - the binaries the update pass needs.
 *
 * requirements/Binaries.json and requirements/Packages.json declare them,
 * pinned, with a probe and a per-platform installer. This module is the only
 * reader: `tools` reports what is present, `tools --install` installs what is
 * missing at the declared version.
 *
 * The list lives in JSON rather than in the shell scripts so a cloner gets
 * the same answer on a fresh machine and CI, and so a version bump is one
 * edit in one file.
 */

import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";

import { Has, Run, Version } from "./Command.ts";

export interface Binary {
	name: string;
	why: string;
	probe: string[];
	installers: Record<string, string>;
}

export interface Package {
	name: string;
	kind: "npm-global" | "cargo" | "system";
	version: string;
	why: string;
	probe: string[];
	installers: Record<string, string>;
}

export interface Requirements {
	binaries: Binary[];
	packages: Package[];
}

const Platform = (): string =>
	process.platform === "darwin"
		? "macos"
		: process.platform === "win32"
			? "windows"
			: "linux";

const Read = <T>(Path: string, Key: string): T[] => {
	if (!existsSync(Path)) {
		return [];
	}
	const Data = JSON.parse(readFileSync(Path, "utf8")) as Record<
		string,
		unknown
	>;
	const Value = Data[Key];
	return Array.isArray(Value) ? (Value as T[]) : [];
};

export const Load = (LandRoot: string): Requirements => {
	const Base = join(LandRoot, "requirements");
	return {
		binaries: Read<Binary>(join(Base, "Binaries.json"), "binaries"),
		packages: Read<Package>(join(Base, "Packages.json"), "packages"),
	};
};

export interface Status {
	name: string;
	version: string;
	present: boolean;
	why: string;
	install: string;
}

export const Inspect = async (
	Requirements: Requirements,
): Promise<Status[]> => {
	const Out: Status[] = [];
	for (const Binary of Requirements.binaries) {
		const [Command, ...Args] = Binary.probe;
		const Present = await Has(Command);
		Out.push({
			name: Binary.name,
			version: Present ? await Version(Command, Args) : "",
			present: Present,
			why: Binary.why,
			install: Binary.installers[Platform()] ?? "",
		});
	}
	for (const Package of Requirements.packages) {
		const [Command, ...Args] = Package.probe;
		const Present = await Has(Command);
		Out.push({
			name: `${Package.name}@${Package.version}`,
			version: Present ? await Version(Command, Args) : "",
			present: Present,
			why: Package.why,
			install: Package.installers[Platform()] ?? "",
		});
	}
	return Out;
};

/** Install one missing tool. Returns true when it ends up present. */
export const Install = async (
	Package: Package,
	LandRoot: string,
): Promise<boolean> => {
	const [Command, ...Args] = Package.probe;
	if (await Has(Command)) {
		return true;
	}
	const Preset = Package.installers[Platform()];
	if (Preset !== undefined && Preset.length > 0) {
		process.stdout.write(`  $ ${Preset}\n`);
		const Result = await Run("/bin/sh", ["-c", Preset], {
			cwd: LandRoot,
			inherit: false,
		});
		if (Result.code !== 0) {
			process.stdout.write(`${Result.stderr.trim()}\n`);
		}
		return Has(Command);
	}
	if (Package.kind === "npm-global") {
		const Result = await Run(
			"pnpm",
			["add", "-g", `${Package.name}@${Package.version}`],
			{
				cwd: LandRoot,
				inherit: false,
			},
		);
		return Result.code === 0 && Has(Command);
	}
	if (Package.kind === "cargo") {
		const Result = await Run(
			"cargo",
			["install", "--locked", Package.name, "--version", Package.version],
			{ cwd: LandRoot, inherit: false },
		);
		return Result.code === 0 && Has(Command);
	}
	return false;
};
