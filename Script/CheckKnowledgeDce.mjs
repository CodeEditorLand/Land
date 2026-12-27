#!/usr/bin/env node
/**
 * # Script/CheckKnowledgeDce.mjs: run the knowledge-driven DCE machine
 *
 * Usage:
 *   node Script/CheckKnowledgeDce.mjs                 regenerate artifacts if changed
 *   node Script/CheckKnowledgeDce.mjs --Check         verify on-disk artifacts are fresh (no writes)
 *   node Script/CheckKnowledgeDce.mjs --Json          print the machine-readable report
 *   node Script/CheckKnowledgeDce.mjs --Profile production-ipc
 *   node Script/CheckKnowledgeDce.mjs --Variant production-ipc+NodeFirst
 *   node Script/CheckKnowledgeDce.mjs --NoServices    skip the static DI service graph
 *   node Script/CheckKnowledgeDce.mjs --Out <file>    also write the plan to <file>
 *
 * Exit codes: 0 when every invariant holds (and, with --Check, every artifact
 * is fresh); 1 otherwise. Writes only `.config/land/generated/knowledge-dce/*`
 * and the generated `RouteDispatch.ts` helper unless --Check is passed.
 */

import { mkdirSync, writeFileSync } from "node:fs";
import { dirname, resolve } from "node:path";

import {
	ArtifactDirectory,
	CheckFreshness,
	DefaultRoot,
	RouteDispatchGenerated,
	Run,
} from "./KnowledgeDce.mjs";

function Usage() {
	return [
		"Usage: node Script/CheckKnowledgeDce.mjs [options]",
		"",
		"  --Root <dir>        Land root (default: repository root).",
		"  --Check             Verify freshness without writing anything.",
		"  --Json              Print the machine-readable report.",
		"  --Profile <name>    Print one profile's decision (tiers/defines/dead branches).",
		"  --Variant <key>     Print one variant's decision (`<profile>+<Overlay>`).",
		"  --NoServices        Skip the static DI service graph stage.",
		"  --Out <file>        Also write the plan JSON to <file>.",
		"  --Help              Show this help.",
		"",
	].join("\n");
}

function Arguments(Argv) {
	const Options = {
		Root: DefaultRoot(),
		Check: false,
		Json: false,
		Profile: null,
		Variant: null,
		Services: true,
		Out: null,
		Help: false,
	};
	for (let Index = 0; Index < Argv.length; Index++) {
		const Arg = Argv[Index];
		if (Arg === "--Check") Options.Check = true;
		else if (Arg === "--Json") Options.Json = true;
		else if (Arg === "--NoServices") Options.Services = false;
		else if (Arg === "--Help" || Arg === "-h") Options.Help = true;
		else if (Arg === "--Root") Options.Root = resolve(Argv[++Index] ?? ".");
		else if (Arg === "--Profile") Options.Profile = Argv[++Index] ?? null;
		else if (Arg === "--Variant") Options.Variant = Argv[++Index] ?? null;
		else if (Arg === "--Out") Options.Out = Argv[++Index] ?? null;
		else {
			throw new Error(`unknown option '${Arg}'`);
		}
	}
	return Options;
}

async function Main() {
	let Options;
	try {
		Options = Arguments(process.argv.slice(2));
	} catch (Error) {
		console.error(`${Error.message}\n\n${Usage()}`);
		process.exitCode = 2;
		return;
	}
	if (Options.Help) {
		console.log(Usage());
		return;
	}

	const Result = await Run(Options.Root, {
		Write: !Options.Check,
		Services: Options.Services,
	});

	const Freshness = Options.Check
		? CheckFreshness(Options.Root, Result)
		: { Fresh: true, Problems: [] };
	const Failed = Result.Invariants.filter((Each) => !Each.Ok);
	const Ok = Failed.length === 0 && Freshness.Fresh;

	if (Options.Out) {
		mkdirSync(dirname(resolve(Options.Out)), { recursive: true });
		writeFileSync(resolve(Options.Out), Result.Texts.Plan, "utf8");
	}

	if (Options.Profile !== null || Options.Variant !== null) {
		const Decision =
			Options.Variant !== null
				? Result.Plan.Variants[Options.Variant]
				: Result.Plan.Profiles[Options.Profile];
		if (!Decision) {
			console.error(
				`unknown ${Options.Variant !== null ? "variant" : "profile"} '${Options.Variant ?? Options.Profile}'`,
			);
			process.exitCode = 1;
			return;
		}
		console.log(JSON.stringify(Decision, null, 2));
		return;
	}

	const Report = {
		ok: Ok,
		mode: Options.Check ? "check" : "generate",
		fresh: Freshness.Fresh,
		problems: Freshness.Problems,
		invariants: Result.Invariants,
		stages: Result.Stages,
		counts: Result.Certificate.Counts,
		written: Options.Check
			? {}
			: {
					Plan: Result.Written.Plan,
					Certificate: Result.Written.Certificate,
					State: Result.Written.State,
					RouteDispatch: Result.Written.RouteDispatch,
				},
		artifacts: {
			Plan: `${ArtifactDirectory}/Plan.json`,
			Certificate: `${ArtifactDirectory}/Certificate.json`,
			State: `${ArtifactDirectory}/State.json`,
			RouteDispatch: RouteDispatchGenerated,
		},
	};

	if (Options.Json) {
		console.log(JSON.stringify(Report, null, 2));
	} else {
		console.log(
			`knowledge-dce ${Ok ? "PASS" : "FAIL"} (${Options.Check ? "freshness check" : "generate"})`,
		);
		for (const Stage of Result.Stages) {
			console.log(
				`  stage ${Stage.Name.padEnd(10)} key=${Stage.Key.slice(0, 12)} digest=${Stage.Digest.slice(0, 12)}`,
			);
		}
		console.log(
			`  profiles=${Report.counts.Profiles} variants=${Report.counts.Variants} capabilities=${Report.counts.Capabilities} sharedDefines=${Report.counts.SharedDefines} definesPerProfile=${Report.counts.DefinesPerProfile} routePrefixes=${Report.counts.RoutePrefixes} pinned=${Report.counts.PinnedPrefixes}`,
		);
		if (Result.Plan.Services) {
			console.log(
				`  services: ${Result.Plan.Services.Ok ? "ok" : "FAIL"} warnings=${Result.Plan.Services.WarningCount} zeroDependent=${Result.Plan.Services.Unused.length} witnessModules=${Result.Plan.Services.DisabledModules.length} disabledImpact=${Result.Plan.Services.DisabledImpact.length}`,
			);
		} else {
			console.log("  services: skipped");
		}
		for (const Invariant of Result.Invariants) {
			console.log(
				`  [${Invariant.Ok ? "ok" : "FAIL"}] ${Invariant.Id}: ${Invariant.Detail}`,
			);
		}
		if (Options.Check) {
			for (const Problem of Freshness.Problems) {
				console.log(`  [stale] ${Problem}`);
			}
		} else {
			const Changed = Object.entries(Result.Written)
				.filter(([, Value]) => Value)
				.map(([Name]) => Name);
			console.log(
				Changed.length === 0
					? "  artifacts unchanged"
					: `  wrote: ${Changed.join(", ")}`,
			);
		}
	}

	if (!Ok) process.exitCode = 1;
}

await Main();
