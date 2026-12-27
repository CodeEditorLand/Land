#!/usr/bin/env node
/**
 * # Script/Validate/CheckDtoContracts: DTO manifest structure and freshness
 *
 * Validates the two authored DTO manifests without a build:
 *
 * - `Element/Common/Configuration/DTO.json`: Schema 1, unique family names,
 *   every family Source exists, Structs is a non-empty list, every Output
 *   (Sky `.d.ts`, Mountain `.rs`) exists, is named after the family and is
 *   produced by exactly one family.
 * - `Element/Mountain/Configuration/DTO.json`: Schema 1; every Mapped,
 *   Pending and Allow row names an existing source file, a valid Struct kind
 *   (`Struct`/`Enum`), non-empty Common/Family/Missing/Owner/Reason fields;
 *   paths are unique within a section and disjoint across sections; Mapped
 *   Mode is `Adapt` or `Alias`.
 *
 * This complements Maintain's `DTOManifest`/`GenerationRegistry` gates with
 * an external check that the generated outputs still exist on disk.
 *
 *   node Script/Validate/CheckDtoContracts.mjs [--Strict] [--Json]
 */
import { join } from "node:path";
import { pathToFileURL } from "node:url";
import { CreateReport, Main } from "./lib/Harness.mjs";
import {
	IsFile,
	ReadJson,
	RepoRoot,
	Sample,
} from "./lib/Repository.mjs";

export const Name = "dto-contracts";

const StructKinds = new Set(["Enum", "Struct"]);
const Modes = new Set(["Adapt", "Alias"]);

function NonEmptyString(Value) {
	return typeof Value === "string" && Value.trim().length > 0;
}

/** Run the DTO manifest checks; returns a report. */
export function Run(Options = {}) {
	const Root = Options.Root ?? RepoRoot;
	const Report = CreateReport(Name);

	// ---- 1. Common manifest -------------------------------------------------

	const CommonPath = join(Root, "Element/Common/Configuration/DTO.json");
	const Common = IsFile(CommonPath) ? ReadJson(CommonPath) : { Ok: false, Error: "missing" };

	if (!Common.Ok) {
		Report.Error("parse Element/Common/Configuration/DTO.json", Common.Error);
	} else {
		const Manifest = Common.Value;
		const Problems = [];
		const Fail = (Message) => Problems.push(Message);

		if (Manifest?.Schema !== 1) {
			Fail(`Schema must be 1, found ${JSON.stringify(Manifest?.Schema)}`);
		}

		const Families = Array.isArray(Manifest?.Families) ? Manifest.Families : null;

		if (!Families) {
			Fail("Families must be an array");
		} else {
			const SeenNames = new Set();
			const SeenOutputs = new Map();
			let OutputCount = 0;

			for (const [Index, Family] of Families.entries()) {
				const Where = `Families[${Index}]${NonEmptyString(Family?.Name) ? ` (${Family.Name})` : ""}`;

				if (!NonEmptyString(Family?.Name)) {
					Fail(`${Where}: Name must be a non-empty string`);
					continue;
				}

				if (SeenNames.has(Family.Name)) {
					Fail(`${Where}: duplicate family name`);
				}

				SeenNames.add(Family.Name);

				if (!NonEmptyString(Family.Source) || !IsFile(join(Root, Family.Source))) {
					Fail(`${Where}: Source '${Family.Source}' does not exist`);
				}

				if (
					!Array.isArray(Family.Structs) ||
					Family.Structs.length === 0 ||
					Family.Structs.some((Each) => !NonEmptyString(Each))
				) {
					Fail(`${Where}: Structs must be a non-empty array of names`);
				}

				const Outputs = Family.Outputs;

				if (!Outputs || typeof Outputs !== "object" || Array.isArray(Outputs)) {
					Fail(`${Where}: Outputs must be an object`);
					continue;
				}

				for (const [Target, Path] of Object.entries(Outputs)) {
					OutputCount++;

					if (Target !== "Sky" && Target !== "Mountain") {
						Fail(`${Where}: unknown Outputs key '${Target}' (expected Sky or Mountain)`);
					}

					if (!NonEmptyString(Path)) {
						Fail(`${Where}: Outputs.${Target} must be a non-empty path`);
						continue;
					}

					if (!IsFile(join(Root, Path))) {
						Fail(`${Where}: generated output ${Path} is missing`);
						continue;
					}

					const Base = Path.split("/").pop() ?? "";

					if (Base !== `${Family.Name}.d.ts` && Base !== `${Family.Name}.rs`) {
						Fail(`${Where}: output ${Path} is not named after family '${Family.Name}'`);
					}

					if (SeenOutputs.has(Path)) {
						Fail(
							`${Where}: output ${Path} is also produced by family '${SeenOutputs.get(Path)}'`,
						);
					}

					SeenOutputs.set(Path, Family.Name);
				}
			}

			Report.Info(
				"Common DTO inventory",
				`${Families.length} families, ${OutputCount} generated outputs`,
			);
		}

		if (Problems.length === 0) {
			Report.Pass(
				"Element/Common/Configuration/DTO.json is structurally valid and every generated output exists",
			);
		} else {
			for (const Problem of Problems) {
				Report.Error("Common DTO manifest", Problem);
			}
		}
	}

	// ---- 2. Mountain manifest ----------------------------------------------

	const MountainPath = join(
		Root,
		"Element/Mountain/Configuration/DTO.json",
	);
	const Mountain = IsFile(MountainPath)
		? ReadJson(MountainPath)
		: { Ok: false, Error: "missing" };

	if (!Mountain.Ok) {
		Report.Error("parse Element/Mountain/Configuration/DTO.json", Mountain.Error);
	} else {
		const Manifest = Mountain.Value;
		const Problems = [];
		const Fail = (Message) => Problems.push(Message);

		if (Manifest?.Schema !== 1) {
			Fail(`Schema must be 1, found ${JSON.stringify(Manifest?.Schema)}`);
		}

		const Sections = [
			["Mapped", ["Common", "Mode"]],
			["Pending", ["Family", "Missing", "Owner"]],
			["Allow", ["Reason"]],
		];
		const PathOwners = new Map();

		for (const [Section, ExtraFields] of Sections) {
			const Rows = Manifest?.[Section];

			if (!Array.isArray(Rows)) {
				Fail(`${Section} must be an array`);
				continue;
			}

			const Seen = new Set();

			for (const [Index, Row] of Rows.entries()) {
				const Where = `${Section}[${Index}]${NonEmptyString(Row?.Path) ? ` (${Row.Path})` : ""}`;

				if (!NonEmptyString(Row?.Path)) {
					Fail(`${Where}: Path must be a non-empty string`);
					continue;
				}

				if (!IsFile(join(Root, Row.Path))) {
					Fail(`${Where}: source file does not exist`);
				}

				if (!StructKinds.has(Row?.Struct)) {
					Fail(`${Where}: Struct '${Row.Struct}' must be Struct or Enum`);
				}

				for (const Field of ExtraFields) {
					if (!NonEmptyString(Row?.[Field])) {
						Fail(`${Where}: ${Field} must be a non-empty string`);
					}
				}

				if (Section === "Mapped" && !Modes.has(Row?.Mode)) {
					Fail(`${Where}: Mode '${Row.Mode}' must be Adapt or Alias`);
				}

				if (Seen.has(Row.Path)) {
					Fail(`${Where}: duplicate path in ${Section}`);
				}

				Seen.add(Row.Path);

				if (PathOwners.has(Row.Path)) {
					Fail(
						`${Where}: path already listed in ${PathOwners.get(Row.Path)}`,
					);
				} else {
					PathOwners.set(Row.Path, Section);
				}
			}

			Report.Info(`${Section} rows`, `${Rows.length} checked`);
		}

		if (Problems.length === 0) {
			Report.Pass(
				"Element/Mountain/Configuration/DTO.json sections are valid, disjoint and every source path exists",
			);
		} else {
			for (const Problem of Problems.slice(0, 60)) {
				Report.Error("Mountain DTO manifest", Problem);
			}

			if (Problems.length > 60) {
				Report.Error(
					"Mountain DTO manifest",
					`… +${Problems.length - 60} more: ${Sample(Problems.slice(60))}`,
				);
			}
		}
	}

	return Report;
}

const IsMain =
	Boolean(process.argv[1]) &&
	import.meta.url === pathToFileURL(process.argv[1]).href;

if (IsMain) {
	Main({
		Name,
		Run,
		Usage: "Usage: node Script/Validate/CheckDtoContracts.mjs [--Strict] [--Json] [--Quiet]",
	});
}
