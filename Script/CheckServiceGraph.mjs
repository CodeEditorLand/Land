#!/usr/bin/env node
/**
 * # Script/CheckServiceGraph.mjs: run the static service-graph gate
 *
 * Usage:
 *   node Script/CheckServiceGraph.mjs
 *   node Script/CheckServiceGraph.mjs --Json
 *   node Script/CheckServiceGraph.mjs --Out Target/service-graph.json
 *   node Script/CheckServiceGraph.mjs --Disabled workbench/contrib/issue/browser/issue.contribution.js
 *   node Script/CheckServiceGraph.mjs --Root <Land root>
 *
 * Errors (exit code 1): a Sky/Wind `__CEL_SERVICES__` read the accessor never
 * populates; a `Resolve()` exposed service with no registrant; a
 * `registerSingleton` decorator that resolves to no service fact; a `State<T>`
 * consumer type with no derived `.manage()` provider.
 *
 * Warnings (exit code 0): bag reads not declared in `CelServicesProbe` and
 * declared keys the accessor never populates (derived drift, no allowlist);
 * zero-dependent services (prune candidates); duplicate service ids/symbols;
 * consumed services with only dynamic registrations; multi-module registrants;
 * unread accessor keys; `.manage()` providers whose type is not derivable from
 * the Rust source; and the impact of Rest's `Disable::Witness` modules.
 *
 * Read-only. Writes only the `--Out` file when given.
 */

import { mkdirSync, writeFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";

import {
	DisabledImpact,
	ProfileReachability,
	Validate,
} from "./ServiceGraph.mjs";

const ScriptRoot = resolve(dirname(fileURLToPath(import.meta.url)), "..");

function Usage() {
	return [
		"Usage: node Script/CheckServiceGraph.mjs [options]",
		"",
		"  --Root <dir>       Land root (default: repository root).",
		"  --Json             Print the machine-readable report instead of text.",
		"  --Out <file>       Also write the JSON report to <file>.",
		"  --Disabled <list>  Comma-separated disabled modules; print registrations",
		"                     they would remove while outside consumers remain.",
		"  --Sides <list>     Comma-separated reachable sides (browser, node, both);",
		"                     include the per-profile pruneCandidates view.",
		"  --NoWitness        Skip the Disable::Witness impact warnings.",
		"  --Help             Show this help.",
	].join("\n");
}

function Arguments(Argv) {
	const Options = {
		Root: ScriptRoot,
		Json: false,
		Out: null,
		Disabled: [],
		Sides: [],
		Witness: true,
		Help: false,
	};

	for (let Index = 0; Index < Argv.length; Index++) {
		const Argument = Argv[Index];

		if (Argument === "--Json" || Argument === "--json") {
			Options.Json = true;
		} else if (Argument === "--NoWitness" || Argument === "--nowitness") {
			Options.Witness = false;
		} else if (Argument === "--Help" || Argument === "--help" || Argument === "-h") {
			Options.Help = true;
		} else if (Argument === "--Root" || Argument === "--root") {
			const Value = Argv[++Index];

			if (!Value) throw new Error("--Root needs a directory");

			Options.Root = resolve(Value);
		} else if (Argument === "--Out" || Argument === "--out") {
			const Value = Argv[++Index];

			if (!Value) throw new Error("--Out needs a file");

			Options.Out = resolve(Value);
		} else if (Argument === "--Disabled" || Argument === "--disabled") {
			const Value = Argv[++Index];

			if (!Value) throw new Error("--Disabled needs a comma-separated module list");

			Options.Disabled = Value.split(",")
				.map((Each) => Each.trim())
				.filter(Boolean);
		} else if (Argument === "--Sides" || Argument === "--sides") {
			const Value = Argv[++Index];

			if (!Value) throw new Error("--Sides needs a comma-separated side list");

			Options.Sides = Value.split(",")
				.map((Each) => Each.trim())
				.filter(Boolean);
		} else {
			throw new Error(`Unknown argument: ${Argument}\n\n${Usage()}`);
		}
	}

	return Options;
}

const Options = Arguments(process.argv.slice(2));

if (Options.Help) {
	console.log(Usage());
	process.exit(0);
}

const Result = Validate(Options.Root, { Witness: Options.Witness });

const Errors = Result.Findings.filter((Finding) => Finding.severity === "error");

const Warnings = Result.Findings.filter(
	(Finding) => Finding.severity === "warning",
);

const Disabled =
	Options.Disabled.length > 0
		? DisabledImpact(Result.Graph, Options.Disabled)
		: [];

const Report = {
	ok: Errors.length === 0,
	summary: Result.Summary,
	findings: Result.Findings,
	unused: Result.Analysis.Unused,
	dynamicOnly: Result.Analysis.DynamicOnly,
	duplicateIds: Result.Analysis.DuplicateIds,
	duplicateSymbols: Result.Analysis.DuplicateSymbols,
	multiRegistrant: Result.Analysis.MultiRegistrant,
	bag: {
		undeclaredReads: Result.Bag.UndeclaredReads,
		unpopulatedReads: Result.Bag.UnpopulatedReads,
		declaredNotPopulated: Result.Bag.DeclaredNotPopulated,
		unreadAccessorKeys: Result.Bag.UnreadAccessorKeys,
		exposed: Result.Bag.Exposed,
	},
	tauri: {
		providers: Result.Tauri.Providers,
		missingProviders: Result.Tauri.MissingProviders,
		unresolvedProviders: Result.Tauri.UnresolvedProviders,
		managedWithoutConsumers: Result.Tauri.ManagedWithoutConsumers,
	},
	disabledImpact: Disabled,
	profile:
		Options.Sides.length > 0
			? ProfileReachability(Result, {
					ReachableSides: Options.Sides,
					DisabledModules: Options.Disabled,
				})
			: null,
};

if (Options.Out) {
	mkdirSync(dirname(Options.Out), { recursive: true });

	writeFileSync(Options.Out, `${JSON.stringify(Report, null, "\t")}\n`);
}

if (Options.Json) {
	console.log(JSON.stringify(Report, null, "\t"));
} else {
	const Summary = Result.Summary;

	console.log(
		`Service graph: ${Report.ok ? "PASS" : "FAIL"} (${Errors.length} errors, ${Warnings.length} warnings)`,
	);

	console.log(
		`  facts: ${Summary.facts.services} services (${Summary.facts.uniqueServiceIds} unique ids), ${Summary.facts.consumers} consumer edges`,
	);

	console.log(
		`  workbench: ${Summary.workbench.registrations} registrations (${Summary.workbench.registerSingleton} registerSingleton, ${Summary.workbench.collectionSet} collection.set) cover ${Summary.workbench.distinctRegistered} service ids; ${Summary.workbench.unresolved} unresolved, ${Summary.workbench.dynamic} dynamic`,
	);

	console.log(
		`  exposed: ${Summary.workbench.exposedResolved} Resolve() services, ${Summary.workbench.exposedUnregistered} without registrant`,
	);

	console.log(
		`  bag: ${Summary.bag.declared} declared / ${Summary.bag.populated} populated / ${Summary.bag.read} read keys; ${Summary.bag.undeclaredReads} undeclared reads, ${Summary.bag.unpopulatedReads} unpopulated reads, ${Summary.bag.declaredNotPopulated} declared-not-populated`,
	);

	console.log(
		`  tauri: ${Summary.tauri.manageCalls} .manage() providers, ${Summary.tauri.derivedManagedTypes} managed types derived from Rust, ${Summary.tauri.stateConsumerTypes} State<T> consumer types across ${Summary.tauri.stateConsumerFiles} files; ${Summary.tauri.missingProviders} unmanaged, ${Summary.tauri.unresolvedProviders} untyped providers`,
	);

	if (Errors.length) {
		console.log("\nErrors:");

		for (const Finding of Errors) {
			console.log(`  [${Finding.id}] ${Finding.message}`);
		}
	}

	if (Warnings.length) {
		console.log("\nWarnings:");

		for (const Finding of Warnings) {
			console.log(`  [${Finding.id}] ${Finding.message}`);
		}
	}

	if (Disabled.length) {
		console.log("\nDisabled-module impact:");

		for (const Entry of Disabled) {
			console.log(
				`  ${Entry.service}: registered only by ${Entry.registrants.join(", ")}; ${Entry.consumersOutside.length} outside consumers remain (${Entry.consumersOutside.slice(0, 6).join(", ")}${Entry.consumersOutside.length > 6 ? ", ..." : ""})`,
			);
		}
	}

	if (Report.profile) {
		console.log(
			`\nProfile sides=[${Report.profile.reachableSides.join(", ")}]: ${Report.profile.pruneCandidates.length} prune candidates (zero-dependent services reachable on these sides)`,
		);
	}

	if (Options.Out) console.log(`\nJSON report: ${Options.Out}`);
}

process.exit(Errors.length === 0 ? 0 : 1);
