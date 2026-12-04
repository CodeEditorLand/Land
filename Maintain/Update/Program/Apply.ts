/**
 * Maintain/Update/Program/Apply.ts - carry out a plan, in order, once.
 *
 * Commands run before writes when both are present, because a tool that
 * resolves versions (cargo upgrade, ncu) has to finish before Land pins what
 * it resolved. A failing command stops the run: a half-applied update is
 * worse than a refused one, and the caller still gets the report.
 *
 * Writes are per-file and re-read immediately before editing, so two entries
 * in one manifest never fight over a stale copy.
 */

import { readFileSync } from "node:fs";

import { Quote, Run } from "./Command.ts";
import {
	ReadCargo,
	ReadNpm,
	SetCargoVersion,
	SetNpmVersion,
	WriteCargo,
	WriteNpm,
	type NpmGroup,
} from "./Manifest.ts";
import type { Action, Plan } from "./Plan.ts";

export interface Outcome {
	ran: string[];
	written: string[];
	skipped: string[];
	failed: string | null;
}

const ApplyCommand = async (
	Action: Action,
	Outcome: Outcome,
): Promise<boolean> => {
	const Command = Action.command ?? "";
	const Args = Action.args ?? [];
	const Label = Quote(Command, Args);
	if (Action.ecosystem === "npm" || Action.ecosystem === "python") {
		process.stdout.write(`  $ ${Label}\n`);
	}
	const Result = await Run(Command, Args, {
		cwd: Action.cwd,
		inherit: false,
	});
	if (Result.code !== 0) {
		process.stdout.write(`  ! ${Label} exited ${Result.code}\n`);
		const Tail = `${Result.stdout}\n${Result.stderr}`
			.trim()
			.split("\n")
			.slice(-20)
			.join("\n");
		if (Tail.length > 0) {
			process.stdout.write(`${Tail}\n`);
		}
		Outcome.failed = Label;
		return false;
	}
	Outcome.ran.push(Label);
	return true;
};

const ApplyWrite = (Action: Action, Outcome: Outcome): boolean => {
	const File = Action.file ?? "";
	const Name = Action.name ?? "";
	const To = Action.to ?? "";
	const Original = readFileSync(File, "utf8");
	if (File.endsWith("Cargo.toml")) {
		const Manifest = ReadCargo(File);
		const Entry = Manifest.entries.find(
			(Candidate) =>
				Candidate.name === Name && Candidate.section === Action.section,
		);
		if (Entry === undefined) {
			Outcome.skipped.push(`${Name}: entry vanished from ${File}`);
			return true;
		}
		if (!SetCargoVersion(Manifest, Entry, To, Action.exact === true)) {
			Outcome.skipped.push(
				`${Name}: ${File} entry cannot be edited safely`,
			);
			return true;
		}
		if (WriteCargo(Manifest, Original)) {
			Outcome.written.push(`${File}: ${Name} -> ${To}`);
		}
		return true;
	}
	const Manifest = ReadNpm(File);
	if (Manifest === null) {
		Outcome.skipped.push(`${File}: not parseable as JSON`);
		return true;
	}
	const Group = (Action.section ?? "dependencies") as NpmGroup;
	if (!SetNpmVersion(Manifest, Group, Name, To)) {
		Outcome.skipped.push(`${Name}: not present in ${File}`);
		return true;
	}
	if (WriteNpm(Manifest)) {
		Outcome.written.push(`${File}: ${Name} -> ${To}`);
	}
	return true;
};

export const Apply = async (Plan: Plan): Promise<Outcome> => {
	const Outcome: Outcome = {
		ran: [],
		written: [],
		skipped: [],
		failed: null,
	};
	const Commands = Plan.actions.filter((Action) => Action.kind === "command");
	const Writes = Plan.actions.filter((Action) => Action.kind === "write");
	for (const Action of Commands) {
		const Ok = await ApplyCommand(Action, Outcome);
		if (!Ok) {
			return Outcome;
		}
	}
	for (const Action of Writes) {
		ApplyWrite(Action, Outcome);
	}
	return Outcome;
};
