/**
 * # Script/Validate/lib/Harness: shared report and flag handling for validators
 *
 * Every validator under `Script/Validate/` builds one `Report` and prints it
 * through `PrintReport`. Severity model:
 *
 * - `error`   fails the run (exit code 1);
 * - `warning` fails only with `--Strict`; it names a real gap that is either
 *             tracked debt or a policy item the owning agent is fixing;
 * - `info`    never fails; used for "skipped because no build output" and for
 *             ratchet debt that went down;
 * - `pass`    printed only when not quiet.
 *
 * Pure and dependency-free. `node --check` clean.
 */

/** Flags every validator accepts, plus the ones it opts into. */
const UniversalBooleans = ["strict", "json", "quiet", "help"];

/**
 * Parse `--Flag`, `--Flag=Value` and `--Flag Value` arguments.
 *
 * @param {string[]} Argv raw `process.argv.slice(2)`.
 * @param {{ Booleans?: string[], Values?: string[] }} [Spec] extra flags.
 * @returns {{ Has: (Name: string) => boolean, Get: (Name: string) => string | undefined, Positional: string[] }}
 */
export function ParseFlags(Argv, Spec = {}) {
	const Booleans = new Set(
		[...UniversalBooleans, ...(Spec.Booleans ?? [])].map((Name) =>
			Name.toLowerCase(),
		),
	);
	const Values = new Set(
		(Spec.Values ?? []).map((Name) => Name.toLowerCase()),
	);
	const Flags = new Map();
	const Positional = [];

	for (let Index = 0; Index < Argv.length; Index++) {
		const Arg = Argv[Index];

		if (Arg === "--") {
			Positional.push(...Argv.slice(Index + 1));
			break;
		}

		if (Arg === "-h") {
			Flags.set("help", true);
			continue;
		}

		if (!Arg.startsWith("--")) {
			Positional.push(Arg);
			continue;
		}

		const Equals = Arg.indexOf("=");
		const Key = (
			Equals === -1 ? Arg.slice(2) : Arg.slice(2, Equals)
		).toLowerCase();

		if (Booleans.has(Key)) {
			Flags.set(
				Key,
				Equals === -1 ? true : Arg.slice(Equals + 1) !== "false",
			);
			continue;
		}

		if (Values.has(Key)) {
			if (Equals !== -1) {
				Flags.set(Key, Arg.slice(Equals + 1));
			} else {
				const Next = Argv[Index + 1];

				if (Next === undefined) {
					throw new Error(`--${Key} needs a value`);
				}

				Flags.set(Key, Next);
				Index++;
			}

			continue;
		}

		throw new Error(`Unknown flag: ${Arg}`);
	}

	return {
		Get: (Name) => Flags.get(Name.toLowerCase()),
		Has: (Name) => Flags.get(Name.toLowerCase()) === true,
		Positional,
	};
}

/**
 * Create one validator report.
 *
 * @param {string} Name short validator name used in the summary line.
 */
export function CreateReport(Name) {
	const Results = [];
	const Push = (Level, Check, Detail = "") => {
		Results.push({
			Check: String(Check),
			Detail: Detail === undefined || Detail === null ? "" : String(Detail),
			Level,
		});
	};

	return {
		Check: (Check, Condition, Detail = "") =>
			Push(Condition ? "pass" : "error", Check, Detail),
		Error: (Check, Detail = "") => Push("error", Check, Detail),
		Info: (Check, Detail = "") => Push("info", Check, Detail),
		Name,
		Pass: (Check, Detail = "") => Push("pass", Check, Detail),
		Results,
		Warn: (Check, Detail = "") => Push("warning", Check, Detail),
	};
}

/** Count results by level. */
export function Summarize(Report) {
	const Counts = { error: 0, info: 0, pass: 0, warning: 0 };

	for (const Result of Report.Results) {
		Counts[Result.Level] = (Counts[Result.Level] ?? 0) + 1;
	}

	return Counts;
}

/**
 * Print a report and return whether the run passed.
 *
 * @param {ReturnType<typeof CreateReport>} Report
 * @param {{ Strict?: boolean, Json?: boolean, Quiet?: boolean }} [Options]
 * @returns {boolean}
 */
export function PrintReport(Report, Options = {}) {
	const { Strict = false, Json = false, Quiet = false } = Options;
	const Counts = Summarize(Report);
	const Ok = Counts.error === 0 && (!Strict || Counts.warning === 0);

	if (Json) {
		console.log(
			JSON.stringify(
				{
					counts: Counts,
					name: Report.Name,
					ok: Ok,
					results: Report.Results,
					strict: Strict,
				},
				null,
				2,
			),
		);

		return Ok;
	}

	for (const Result of Report.Results) {
		if (Result.Level === "pass") {
			if (!Quiet) {
				console.log(
					`PASS  ${Result.Check}${Result.Detail ? ` :: ${Result.Detail}` : ""}`,
				);
			}

			continue;
		}

		if (Result.Level === "info") {
			if (!Quiet) {
				console.log(
					`INFO  ${Result.Check}${Result.Detail ? ` :: ${Result.Detail}` : ""}`,
				);
			}

			continue;
		}

		const Label = Result.Level === "error" ? "FAIL" : "WARN";

		console.log(
			`${Label}  ${Result.Check}${Result.Detail ? ` :: ${Result.Detail}` : ""}`,
		);
	}

	console.log(
		`\n${Report.Name}: ${Counts.pass} passed, ${Counts.error} failed` +
			`${Counts.warning ? `, ${Counts.warning} warning(s)` : ""}` +
			`${Strict ? " [strict]" : ""}`,
	);

	return Ok;
}

/**
 * Run a validator entry point from `process.argv`: parse flags, run, print,
 * set `process.exitCode`.
 *
 * @param {{ Name: string, Run: (Options: any) => any, Booleans?: string[], Values?: string[], Usage?: string }} Definition
 */
export function Main(Definition) {
	let Flags;

	try {
		Flags = ParseFlags(process.argv.slice(2), {
			Booleans: Definition.Booleans ?? [],
			Values: Definition.Values ?? [],
		});
	} catch (Cause) {
		console.error(
			`error: ${Cause instanceof Error ? Cause.message : String(Cause)}`,
		);
		process.exitCode = 2;

		return;
	}

	if (Flags.Has("help")) {
		console.log(
			Definition.Usage ??
				`Usage: node Script/Validate/${Definition.Name}.mjs [--Strict] [--Json] [--Quiet]`,
		);

		return;
	}

	try {
		const Report = Definition.Run({
			Json: Flags.Has("json"),
			Quiet: Flags.Has("quiet"),
			Strict: Flags.Has("strict"),
			Update: Flags.Has("update"),
			UpdateBaseline: Flags.Has("updatebaseline"),
			...Object.fromEntries(
				(Definition.Booleans ?? []).map((Name) => [
					Name,
					Flags.Has(Name),
				]),
			),
			...Object.fromEntries(
				(Definition.Values ?? []).map((Name) => [
					Name,
					Flags.Get(Name),
				]),
			),
		});

		if (!Report) {
			process.exitCode = 1;

			return;
		}

		const Ok = PrintReport(Report, {
			Json: Flags.Has("json"),
			Quiet: Flags.Has("quiet"),
			Strict: Flags.Has("strict"),
		});

		if (!Ok) {
			process.exitCode = 1;
		}
	} catch (Cause) {
		console.error(
			`error: ${Cause instanceof Error ? (Cause.stack ?? Cause.message) : String(Cause)}`,
		);
		process.exitCode = 2;
	}
}
