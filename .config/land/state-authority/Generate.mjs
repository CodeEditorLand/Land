#!/usr/bin/env node
/**
 * # Land/.config/land/state-authority/Generate.mjs: writes or checks the state-authority matrix.
 *
 * ## Contract
 *
 * - `node .config/land/state-authority/Generate.mjs`: regenerates
 *   `.config/land/generated/state-authority/Matrix.json` from `Derive.mjs`.
 * - `node .config/land/state-authority/Generate.mjs --check`: exits non-zero
 *   with the first differing domain when the checked-in matrix is stale.
 * - `--print`: prints the derived matrix to stdout without writing.
 *
 * ## Limits
 *
 * - Static derivation only; see `Derive.mjs` limits.
 */

import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

import { DeriveStateAuthority } from "./Derive.mjs";

const Here = path.dirname(fileURLToPath(import.meta.url));

const Root = path.resolve(Here, "../../..");

const OutputPath = path.join(
	Root,
	".config/land/generated/state-authority/Matrix.json",
);

const Serialize = (Value) => `${JSON.stringify(Value, null, "\t")}\n`;

const Main = () => {
	const Arguments = process.argv.slice(2);

	const Derived = DeriveStateAuthority(Root);

	if (Arguments.includes("--print")) {
		process.stdout.write(Serialize(Derived));

		return 0;
	}

	if (Arguments.includes("--check")) {
		if (!fs.existsSync(OutputPath)) {
			console.error(`state-authority: missing ${OutputPath}`);

			return 1;
		}

		const CheckedIn = JSON.parse(fs.readFileSync(OutputPath, "utf8"));

		if (Serialize(CheckedIn) === Serialize(Derived)) {
			console.log(
				`state-authority: Matrix.json is current (${Derived.Summary.Domains} domains, ${Derived.Summary.Deleted} deleted, ${Derived.Summary.Gated} gated, ${Derived.Summary.Pending} pending, ${Derived.Summary.ReportOnly} report-only)`,
			);

			return 0;
		}

		const Domains = new Set([
			...Object.keys(CheckedIn.SourceDigests ?? {}),

			...Object.keys(Derived.SourceDigests),
		]);

		const Changed = Array.from(Domains).filter(
			(Key) => CheckedIn.SourceDigests?.[Key] !== Derived.SourceDigests[Key],
		);

		console.error(
			`state-authority: Matrix.json is stale. Run node .config/land/state-authority/Generate.mjs. Changed sources: ${Changed.join(", ") || "(domain rows or summary)"}`,
		);

		return 1;
	}

	fs.mkdirSync(path.dirname(OutputPath), { recursive: true });

	fs.writeFileSync(OutputPath, Serialize(Derived), "utf8");

	console.log(
		`state-authority: wrote ${path.relative(Root, OutputPath)} (${Derived.Summary.Domains} domains)`,
	);

	return 0;
};

process.exitCode = Main();
