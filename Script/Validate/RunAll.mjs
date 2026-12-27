#!/usr/bin/env node
/**
 * # Script/Validate/RunAll: run every static validator in one pass
 *
 *   node Script/Validate/RunAll.mjs [--Strict] [--Json] [--Quiet]
 *       [--Only profiles,golden,...] [--Update] [--UpdateBaseline]
 *       [--Dir <path>] [--MaxTotalBytes <n>] [--MaxFileBytes <n>]
 *       [--Require] [--Production]
 *
 * Exit code 0 only when every selected validator passes. `--Strict` turns
 * warnings (tracked debt) into failures. `--Update` refreshes the golden
 * snapshot; `--UpdateBaseline` refreshes the shared-framework ratchet.
 *
 * Tauri ACL/permission/CSP validation is owned by
 * `Script/VerifyTauriSurface.mjs` (generated-ipc-assets) and is intentionally
 * not duplicated here.
 */
import { pathToFileURL } from "node:url";
import * as BundleDce from "./CheckBundleDce.mjs";
import * as Defines from "./CheckDefines.mjs";
import * as DtoContracts from "./CheckDtoContracts.mjs";
import * as FactDerivedKeys from "./CheckFactDerivedKeys.mjs";
import * as Golden from "./CheckGolden.mjs";
import * as KnowledgeDceParity from "./CheckKnowledgeDceParity.mjs";
import * as Profiles from "./CheckProfiles.mjs";
import * as RuntimeTs from "./CheckRuntimeTs.mjs";
import * as SharedFramework from "./CheckSharedFramework.mjs";
import * as TauriConfig from "./CheckTauriConfig.mjs";
import { Main } from "./lib/Harness.mjs";

export const Name = "validate";

/** Validators in execution order. */
export const Checkers = [
	Profiles,
	Golden,
	Defines,
	TauriConfig,
	DtoContracts,
	RuntimeTs,
	FactDerivedKeys,
	KnowledgeDceParity,
	SharedFramework,
	BundleDce,
];

/** Run every selected validator and return one aggregated report. */
export function Run(Options = {}) {
	const Only = Options.Only
		? String(Options.Only)
				.split(",")
				.map((Each) => Each.trim())
				.filter(Boolean)
		: null;
	const Selected = Checkers.filter(
		(Checker) => !Only || Only.includes(Checker.Name),
	);
	const Results = [];
	const Ran = [];

	if (Only) {
		const Known = new Set(Checkers.map((Checker) => Checker.Name));
		const Unknown = Only.filter((Each) => !Known.has(Each));

		for (const Name of Unknown) {
			Results.push({
				Check: `[validate] unknown validator '${Name}'`,
				Detail: `known: ${[...Known].join(", ")}`,
				Level: "error",
			});
		}
	}

	for (const Checker of Selected) {
		let Report;

		try {
			Report = Checker.Run(Options);
		} catch (Cause) {
			Results.push({
				Check: `[${Checker.Name}] validator crashed`,
				Detail:
					Cause instanceof Error
						? (Cause.stack ?? Cause.message)
						: String(Cause),
				Level: "error",
			});
			continue;
		}

		Ran.push(Checker.Name);

		for (const Result of Report.Results) {
			Results.push({
				...Result,
				Check: `[${Checker.Name}] ${Result.Check}`,
			});
		}
	}

	return {
		Name: `${Name} (${Ran.join(", ")})`,
		Results,
	};
}

const IsMain =
	Boolean(process.argv[1]) &&
	import.meta.url === pathToFileURL(process.argv[1]).href;

if (IsMain) {
	Main({
		Booleans: ["Production", "Require", "Update", "UpdateBaseline"],
		Name: "RunAll",
		Run,
		Usage: [
			"Usage: node Script/Validate/RunAll.mjs [--Strict] [--Json] [--Quiet] [--Only <names>]",
			"       [--Update] [--UpdateBaseline] [--Dir <path>] [--MaxTotalBytes <n>]",
			"       [--MaxFileBytes <n>] [--Require] [--Production]",
			"",
			`Validators: ${Checkers.map((Checker) => Checker.Name).join(", ")}`,
		].join("\n"),
		Values: ["Dir", "MaxFileBytes", "MaxTotalBytes", "Only"],
	});
}
