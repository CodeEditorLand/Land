#!/usr/bin/env node
/**
 * Maintain/Update/Program/Index.ts - the update pass entry point.
 *
 *   node Maintain/Update/Program/Index.ts scopes
 *   node Maintain/Update/Program/Index.ts plan    [--mode=] [--dangerous]
 *   node Maintain/Update/Program/Index.ts apply   [--mode=] [--dangerous] [--dry-run]
 *   node Maintain/Update/Program/Index.ts pin
 *   node Maintain/Update/Program/Index.ts install [--mode=]
 *   node Maintain/Update/Program/Index.ts tools   [--install]
 *
 * Everything below is policy: Policy.json says what may change, Registry.json
 * says who owns which dependency, the manifests say what is declared today.
 * No script in Maintain/Update/ carries a version of its own.
 */
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";

import { Apply } from "./Apply.ts";
import { Quote, Run } from "./Command.ts";
import { Build, type Plan } from "./Plan.ts";
import {
	Describe,
	Load as LoadPolicy,
	Override,
	type Policy,
} from "./Policy.ts";
import { FromPolicy } from "./Registry.ts";
import { Discover } from "./Scope.ts";
import { Inspect, Install, Load as LoadTools } from "./Tools.ts";

const Here = dirname(fileURLToPath(import.meta.url));
const LandRoot = resolve(Here, "../../..");

const Flags = (Args: string[]): Map<string, string> => {
	const Out = new Map<string, string>();
	for (const Arg of Args) {
		if (!Arg.startsWith("--")) {
			continue;
		}
		const [Key, Value] = Arg.slice(2).split("=");
		Out.set(Key, Value ?? "true");
	}
	return Out;
};

const Banner = (Title: string) => {
	process.stdout.write("----------------------------------------\n");
	process.stdout.write(`${Title}\n`);
	process.stdout.write("----------------------------------------\n");
};

const Show = (Plan: Plan) => {
	process.stdout.write(`mode: ${Plan.mode} - ${Plan.summary}\n`);
	for (const Action of Plan.actions) {
		const Where =
			Action.kind === "write"
				? `${Action.file}`
				: (Action.cwd ?? LandRoot);
		const What =
			Action.kind === "write"
				? Action.label
				: Quote(Action.command ?? "", Action.args ?? []);
		process.stdout.write(
			`  ${Action.ecosystem}\t${Action.kind}\t${What}\t${Where}\n`,
		);
	}
	for (const Refusal of Plan.refusals) {
		process.stdout.write(
			`  refuse\t${Refusal.name}\t${Refusal.reason}\t${Refusal.file}\n`,
		);
	}
	for (const Note of Plan.notes) {
		process.stdout.write(`  note\t${Note.text}\n`);
	}
};

const main = async () => {
	const [Command = "plan", ...Rest] = process.argv.slice(2);
	const Flags_ = Flags(Rest);
	const Policy: Policy = Override(LoadPolicy(LandRoot), {
		mode: Flags_.get("mode"),
		dangerous: Flags_.get("dangerous") === "true",
	});
	const Registry = FromPolicy(Policy);
	const Ecosystem = Flags_.get("ecosystem");
	const Manifests = Discover(LandRoot, Policy).filter(
		(Manifest) => Ecosystem === undefined || Manifest.kind === Ecosystem,
	);

	if (Command === "scopes") {
		Banner("Update: scopes");
		process.stdout.write(`${Describe(Policy)}\n`);
		for (const Manifest of Manifests) {
			process.stdout.write(
				`  ${Manifest.kind}\t${Manifest.scope}\t${Manifest.path}\n`,
			);
		}
		process.stdout.write(`total: ${Manifests.length} manifest(s)\n`);
		return 0;
	}

	if (Command === "tools") {
		Banner("Update: requirements");
		const Requirements = LoadTools(LandRoot);
		if (Flags_.get("install") === "true") {
			for (const Package of [...Requirements.packages]) {
				const Ok = await Install(Package, LandRoot);
				process.stdout.write(
					`  ${Ok ? "ok" : "fail"}\t${Package.name}@${Package.version}\n`,
				);
			}
		}
		const Status = await Inspect(Requirements);
		let Missing = 0;
		for (const Entry of Status) {
			if (!Entry.present) {
				Missing += 1;
			}
			process.stdout.write(
				`  ${Entry.present ? "ok" : "missing"}\t${Entry.name}\t${Entry.version}\t${Entry.why}\n`,
			);
			if (!Entry.present && Entry.install.length > 0) {
				process.stdout.write(`        install: ${Entry.install}\n`);
			}
		}
		return Missing === 0 ? 0 : 1;
	}

	const Intent =
		Command === "install"
			? "install"
			: Command === "pin"
				? "pin"
				: "update";
	const Plan = Build(LandRoot, Policy, Registry, Manifests, Intent);
	if (Ecosystem !== undefined) {
		Plan.actions = Plan.actions.filter(
			(Action) => Action.ecosystem === Ecosystem,
		);
		Plan.refusals = Plan.refusals.filter((Refusal) =>
			Ecosystem === "cargo" ? Refusal.file.endsWith("Cargo.toml") : true,
		);
	}

	if (Command === "verify") {
		Banner("Update: verify");
		if (Policy.verify.command.length === 0) {
			process.stdout.write("no verify command in Policy.json\n");
			return 0;
		}
		process.stdout.write(`$ ${Policy.verify.command}\n`);
		const Result = await Run("/bin/sh", ["-c", Policy.verify.command], {
			cwd: LandRoot,
			inherit: false,
			timeout: Policy.verify.timeout,
		});
		process.stdout.write(`${Result.stdout}${Result.stderr}`);
		return Result.code;
	}

	if (Command === "plan" || Flags_.get("dry-run") === "true") {
		Banner(`Update: plan (${Describe(Policy)})`);
		Show(Plan);
		return 0;
	}

	if (Command === "plan" || Flags_.get("dry-run") === "true") {
		Banner(`Update: plan (${Describe(Policy)})`);
		Show(Plan);
		return Plan.refusals.length > 0 && Policy.mode === "latest" ? 0 : 0;
	}

	Banner(`Update: ${Command} (${Describe(Policy)})`);
	Show(Plan);
	process.stdout.write("----------------------------------------\n");
	const Outcome = await Apply(Plan);
	for (const Line of Outcome.written) {
		process.stdout.write(`  wrote\t${Line}\n`);
	}
	for (const Line of Outcome.skipped) {
		process.stdout.write(`  skip\t${Line}\n`);
	}
	process.stdout.write(
		`done: ${Outcome.ran.length} command(s), ${Outcome.written.length} write(s), ${Outcome.skipped.length} skipped\n`,
	);
	if (Outcome.failed !== null) {
		process.stdout.write(`FAILED: ${Outcome.failed}\n`);
		return 1;
	}
	return 0;
};

main().then(
	(Code) => {
		process.exitCode = Code;
	},
	(Error: unknown) => {
		process.stderr.write(`update: ${(Error as Error).message}\n`);
		process.exitCode = 1;
	},
);
