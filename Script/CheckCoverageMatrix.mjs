#!/usr/bin/env node
/**
 * # Script/CheckCoverageMatrix.mjs: verify the derived tables of the coverage
 * matrix
 *
 * `Documentation/GitHub/VSCode-API-Coverage-Matrix.md` carries a
 * `Coverage summary` section whose counts are derived from the per-operation
 * tables in section 1. This script recomputes those counts from the rows and
 * compares them with the summary, so an edit to a row cannot leave the
 * summary stale.
 *
 * Usage:
 *   node Script/CheckCoverageMatrix.mjs
 *   node Script/CheckCoverageMatrix.mjs --Fix
 *   node Script/CheckCoverageMatrix.mjs --Matrix <path>
 *
 * `--Fix` rewrites only the derived numbers in the two summary tables and the
 * operation count in the summary prose; every other line is preserved.
 *
 * Limits: checks the status vocabulary, the per-row shape, duplicate
 * operations inside a namespace group, the top-level status table, the
 * namespace table and the prose operation count. It does not verify that a
 * status claim matches the implementation.
 */

import { readFileSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const Root = join(dirname(fileURLToPath(import.meta.url)), "..");
const DefaultMatrix = join(
	Root,
	"Documentation",
	"GitHub",
	"VSCode-API-Coverage-Matrix.md",
);

// `Working (always undefined)` is folded into `Working (limits)` in the
// namespace table, as the matrix note beside the table says.
const FoldedIntoLimits = "Working (always undefined)";

function Usage() {
	return [
		"Usage: node Script/CheckCoverageMatrix.mjs [--Fix] [--Matrix <path>]",
		"",
		"  --Fix            Rewrite the derived summary tables from section 1.",
		"  --Matrix <path>  Check another copy of the matrix file.",
	].join("\n");
}

function Arguments(argv) {
	let Matrix = DefaultMatrix;
	let Fix = false;

	for (let Index = 0; Index < argv.length; Index++) {
		const Arg = argv[Index];

		if (Arg === "--Fix" || Arg === "--fix") {
			Fix = true;
		} else if (Arg === "--Matrix" || Arg === "--matrix") {
			const Value = argv[++Index];

			if (!Value) {
				throw new Error("--Matrix needs a path");
			}

			Matrix = resolve(Value);
		} else if (Arg === "--Help" || Arg === "--help" || Arg === "-h") {
			console.log(Usage());
			process.exit(0);
		} else {
			throw new Error(`Unknown argument: ${Arg}\n\n${Usage()}`);
		}
	}

	return { Fix, Matrix };
}

/** Split one Markdown table row into trimmed cells. */
function Cells(Line) {
	let Trimmed = Line.trim();

	if (Trimmed.startsWith("|")) {
		Trimmed = Trimmed.slice(1);
	}

	if (Trimmed.endsWith("|")) {
		Trimmed = Trimmed.slice(0, -1);
	}

	return Trimmed.split("|").map((Cell) => Cell.trim());
}

function IsSeparator(Cells) {
	return (
		Cells.length > 0 &&
		Cells.every((Cell) => /^:?-+:?$/.test(Cell.replace(/\s/g, "")))
	);
}

/** Strip inline code ticks and surrounding whitespace. */
function Clean(Cell) {
	return Cell.replace(/`/g, "").trim();
}

function FindSection(Lines, Pattern) {
	const Start = Lines.findIndex((Line) => Pattern.test(Line));

	if (Start === -1) {
		return null;
	}

	let End = Lines.length;

	for (let Index = Start + 1; Index < Lines.length; Index++) {
		if (/^## /.test(Lines[Index])) {
			End = Index;
			break;
		}
	}

	return { End, Start };
}

/**
 * Collect every Markdown table in `Lines[From..To)`. Each table records the
 * header line, the data rows and the exclusive end line so `--Fix` can replace
 * just that block.
 */
function Tables(Lines, From, To) {
	const Found = [];
	let Index = From;

	while (Index < To) {
		if (!Lines[Index].trim().startsWith("|")) {
			Index++;
			continue;
		}

		const HeaderLine = Index;
		const Header = Cells(Lines[Index]);
		Index++;

		if (Index < To && IsSeparator(Cells(Lines[Index]))) {
			Index++;
		}

		const Rows = [];

		while (Index < To && Lines[Index].trim().startsWith("|")) {
			Rows.push({ Cells: Cells(Lines[Index]), Line: Index });
			Index++;
		}

		Found.push({ EndLine: Index, Header, HeaderLine, Rows });
	}

	return Found;
}

function Legend(Lines) {
	const Section = FindSection(Lines, /^## Legend/);

	if (!Section) {
		return null;
	}

	const Table = Tables(Lines, Section.Start, Section.End).find(
		(Candidate) =>
			Candidate.Header.length >= 2 &&
			Candidate.Header[0] === "Status" &&
			Candidate.Header[1] === "Meaning",
	);

	return Table ? Table.Rows.map((Row) => Clean(Row.Cells[0])) : null;
}

/**
 * Parse section 1: one group per `###` heading, one `Operation` table per
 * group. Returns the groups in document order plus any structural errors.
 */
function Operations(Lines, Vocabulary) {
	const Section = FindSection(Lines, /^## 1\. /);
	const Errors = [];
	const Groups = [];

	if (!Section) {
		Errors.push("could not find the `## 1.` operations section");
		return { Errors, Groups };
	}

	let Group = null;
	let Index = Section.Start + 1;

	while (Index < Section.End) {
		const Line = Lines[Index];

		if (Line.startsWith("### ")) {
			const Display = Line.slice(4)
				.replace(/\u2001.*$/, "")
				.trim();

			Group = { Display, Key: Clean(Display), Rows: [] };
			Groups.push(Group);
			Index++;
			continue;
		}

		if (!Line.trim().startsWith("|")) {
			Index++;
			continue;
		}

		const Header = Cells(Line);
		const TableLine = Index;
		Index++;

		if (Index < Section.End && IsSeparator(Cells(Lines[Index]))) {
			Index++;
		}

		while (Index < Section.End && Lines[Index].trim().startsWith("|")) {
			const RowCells = Cells(Lines[Index]);
			const Where = `line ${Index + 1}`;

			if (Header[0] === "Operation") {
				if (!Group) {
					Errors.push(`${Where}: operation table before any heading`);
				} else if (RowCells.length !== Header.length) {
					Errors.push(
						`${Where}: expected ${Header.length} cells, found ${RowCells.length}`,
					);
				} else {
					const Operation = Clean(RowCells[0]);
					const Status = Clean(RowCells[2]);

					if (!Operation) {
						Errors.push(`${Where}: empty Operation cell`);
					}

					if (!Vocabulary.includes(Status)) {
						Errors.push(
							`${Where}: status \`${Status}\` is not in the Legend status table`,
						);
					}

					if (
						Group.Rows.some(
							(Existing) => Existing.Operation === Operation,
						)
					) {
						Errors.push(
							`${Where}: duplicate operation \`${Operation}\` in ${Group.Key}`,
						);
					}

					Group.Rows.push({
						Line: Index,
						Operation,
						Primary: Clean(RowCells[1]),
						Status,
					});
				}
			}

			Index++;
		}

		if (Header[0] !== "Operation") {
			Errors.push(
				`line ${TableLine + 1}: expected an \`Operation\` table under ${Group ? Group.Key : "section 1"}`,
			);
		}
	}

	return { Errors, Groups };
}

function ZeroCounts(Vocabulary) {
	return Object.fromEntries(Vocabulary.map((Status) => [Status, 0]));
}

function StatusCounts(Groups, Vocabulary) {
	const Counts = ZeroCounts(Vocabulary);

	for (const Group of Groups) {
		for (const Row of Group.Rows) {
			Counts[Row.Status] = (Counts[Row.Status] ?? 0) + 1;
		}
	}

	return Counts;
}

function GroupCounts(Group, Vocabulary) {
	const Counts = ZeroCounts(Vocabulary);

	for (const Row of Group.Rows) {
		Counts[Row.Status] = (Counts[Row.Status] ?? 0) + 1;
	}

	const Representable = new Set([
		"Working",
		"Partial",
		"Working (limits)",
		FoldedIntoLimits,
	]);
	const Unrepresentable = Object.entries(Counts).filter(
		([Status, Count]) => Count > 0 && !Representable.has(Status),
	);

	return {
		Limits:
			(Counts["Working (limits)"] ?? 0) + (Counts[FoldedIntoLimits] ?? 0),
		Operations: Group.Rows.length,
		Partial: Counts["Partial"] ?? 0,
		Unrepresentable,
		Working: Counts["Working"] ?? 0,
	};
}

function Integer(Cell) {
	return /^\d+$/.test(Cell) ? Number(Cell) : null;
}

function DisplayWidth(Value) {
	return [...Value].length;
}

/** Render one aligned Markdown table (header, separator, rows). */
function Render(Header, Rows) {
	const Widths = Header.map((Cell, Column) =>
		Math.max(
			DisplayWidth(Cell),
			...Rows.map((Row) => DisplayWidth(Row[Column] ?? "")),
		),
	);
	const Format = (Row) =>
		`| ${Row.map((Cell, Column) => Cell + " ".repeat(Widths[Column] - DisplayWidth(Cell))).join(" | ")} |`;

	return [
		Format(Header),
		`| ${Widths.map((Width) => "-".repeat(Width)).join(" | ")} |`,
		...Rows.map(Format),
	];
}

function Main() {
	const { Matrix, Fix } = Arguments(process.argv.slice(2));
	const Text = readFileSync(Matrix, "utf8");
	const Eol = Text.includes("\r\n") ? "\r\n" : "\n";
	const Lines = Text.split(/\r?\n/);
	const Errors = [];
	const Drifts = [];

	const Vocabulary = Legend(Lines);

	if (!Vocabulary || Vocabulary.length === 0) {
		console.error(
			"error: could not read the status vocabulary from `## Legend`",
		);
		process.exit(1);
	}

	const { Groups, Errors: OperationErrors } = Operations(Lines, Vocabulary);
	Errors.push(...OperationErrors);

	const Counts = StatusCounts(Groups, Vocabulary);
	const Total = Groups.reduce((Sum, Group) => Sum + Group.Rows.length, 0);

	const Summary = FindSection(Lines, /^## Coverage summary/);
	const SummaryTables = Summary
		? Tables(Lines, Summary.Start, Summary.End)
		: [];
	const StatusTable = SummaryTables.find(
		(Table) =>
			Table.Header.length === 2 &&
			Table.Header[0] === "Status" &&
			Table.Header[1] === "Operations",
	);
	const NamespaceTable = SummaryTables.find(
		(Table) =>
			Table.Header.length === 5 &&
			Table.Header[0] === "Namespace group" &&
			Table.Header[1] === "Operations",
	);

	if (!StatusTable) {
		Errors.push(
			"`## Coverage summary` is missing the `| Status | Operations |` table",
		);
	}

	if (!NamespaceTable) {
		Errors.push(
			"`## Coverage summary` is missing the `| Namespace group | ... |` table",
		);
	}

	// Top-level status summary.
	if (StatusTable) {
		const Listed = new Map();

		for (const Row of StatusTable.Rows) {
			const Status = Clean(Row.Cells[0]);
			const Value = Integer(Row.Cells[1]);

			if (!Vocabulary.includes(Status)) {
				Errors.push(
					`summary line ${Row.Line + 1}: unknown status \`${Status}\``,
				);
				continue;
			}

			if (Value === null) {
				Errors.push(
					`summary line ${Row.Line + 1}: \`${Row.Cells[1]}\` is not an operation count`,
				);
				continue;
			}

			if (Listed.has(Status)) {
				Errors.push(
					`summary line ${Row.Line + 1}: duplicate status \`${Status}\``,
				);
				continue;
			}

			Listed.set(Status, Value);

			if (Value !== Counts[Status]) {
				Drifts.push(
					`status table: \`${Status}\` lists ${Value}, section 1 has ${Counts[Status]}`,
				);
			}
		}

		for (const Status of Vocabulary) {
			if (Counts[Status] > 0 && !Listed.has(Status)) {
				Drifts.push(
					`status table: missing \`${Status}\` (${Counts[Status]} in section 1)`,
				);
			}
		}
	}

	// Namespace-group summary.
	if (NamespaceTable) {
		const Listed = new Map();

		for (const Row of NamespaceTable.Rows) {
			const Key = Clean(Row.Cells[0]);

			if (Listed.has(Key)) {
				Errors.push(
					`summary line ${Row.Line + 1}: duplicate namespace group \`${Key}\``,
				);
				continue;
			}

			const Values = Row.Cells.slice(1).map(Integer);

			if (Values.some((Value) => Value === null)) {
				Errors.push(
					`summary line ${Row.Line + 1}: namespace counts must be integers`,
				);
				continue;
			}

			Listed.set(Key, { Row, Values });
		}

		for (const Group of Groups) {
			const Expected = GroupCounts(Group, Vocabulary);

			for (const [Status, Count] of Expected.Unrepresentable) {
				Errors.push(
					`${Group.Key}: ${Count} row(s) with status \`${Status}\` have no column in the namespace table`,
				);
			}

			const Entry = Listed.get(Group.Key);

			if (!Entry) {
				Drifts.push(`namespace table: missing group \`${Group.Key}\``);
				continue;
			}

			const Want = [
				Expected.Operations,
				Expected.Working,
				Expected.Limits,
				Expected.Partial,
			];
			const Names = [
				"Operations",
				"Working",
				"Working (limits)",
				"Partial",
			];

			for (let Column = 0; Column < Want.length; Column++) {
				if (Entry.Values[Column] !== Want[Column]) {
					Drifts.push(
						`namespace table: \`${Group.Key}\` ${Names[Column]} lists ${Entry.Values[Column]}, section 1 has ${Want[Column]}`,
					);
				}
			}

			Listed.delete(Group.Key);
		}

		for (const Key of Listed.keys()) {
			Drifts.push(
				`namespace table: group \`${Key}\` has no section in section 1`,
			);
		}
	}

	// The prose operation count beside the summary.
	let TotalLine = null;

	if (Summary) {
		for (let Index = Summary.Start; Index < Summary.End; Index++) {
			const Match = Lines[Index].match(/\((\d+) operations\)/);

			if (Match) {
				TotalLine = Index;

				if (Number(Match[1]) !== Total) {
					Drifts.push(
						`summary prose: lists ${Match[1]} operations, section 1 has ${Total}`,
					);
				}

				break;
			}
		}
	}

	if (Errors.length > 0) {
		for (const Error of Errors) {
			console.error(`error: ${Error}`);
		}

		console.error(
			`\nCoverage matrix has ${Errors.length} structural error(s); nothing was written.`,
		);
		process.exit(1);
	}

	if (Drifts.length === 0) {
		console.log(
			`Coverage matrix is consistent: ${Total} operations across ${Groups.length} namespace groups.`,
		);
		process.exit(0);
	}

	for (const Drift of Drifts) {
		console.error(`drift: ${Drift}`);
	}

	if (!Fix) {
		console.error(
			`\nCoverage matrix has ${Drifts.length} drift(s). Run with --Fix to regenerate the derived summary tables.`,
		);
		process.exit(1);
	}

	const Replacements = [];

	if (StatusTable) {
		const Rows = Vocabulary.filter((Status) => Counts[Status] > 0).map(
			(Status) => [Status, String(Counts[Status])],
		);

		Replacements.push({
			From: StatusTable.HeaderLine,
			Lines: Render(StatusTable.Header, Rows),
			To: StatusTable.EndLine,
		});
	}

	if (NamespaceTable) {
		const Rows = Groups.map((Group) => {
			const Expected = GroupCounts(Group, Vocabulary);

			return [
				Group.Display,
				String(Expected.Operations),
				String(Expected.Working),
				String(Expected.Limits),
				String(Expected.Partial),
			];
		});

		Replacements.push({
			From: NamespaceTable.HeaderLine,
			Lines: Render(NamespaceTable.Header, Rows),
			To: NamespaceTable.EndLine,
		});
	}

	if (TotalLine !== null) {
		Replacements.push({
			From: TotalLine,
			Lines: [
				Lines[TotalLine].replace(
					/\(\d+ operations\)/,
					`(${Total} operations)`,
				),
			],
			To: TotalLine + 1,
		});
	}

	for (const Replacement of Replacements.sort((A, B) => B.From - A.From)) {
		Lines.splice(
			Replacement.From,
			Replacement.To - Replacement.From,
			...Replacement.Lines,
		);
	}

	writeFileSync(Matrix, Lines.join(Eol), "utf8");
	console.log(
		`Updated ${Matrix}: fixed ${Drifts.length} drift(s) (${Total} operations across ${Groups.length} namespace groups).`,
	);
}

try {
	Main();
} catch (Cause) {
	console.error(
		`error: ${Cause instanceof Error ? Cause.message : String(Cause)}`,
	);
	process.exit(1);
}
