#!/usr/bin/env node
/**
 * # Script/Watch.mjs: the Rest live provider for `pnpm tauri dev`
 *
 * Starts `Rest Watch --Live` on the Tauri dev URL and keeps the provider in
 * the foreground. Tauri's `beforeDevCommand` runs this script; Rest's own
 * watcher re-runs the turbo `prepublishOnly` tasks for changed packages.
 */

import { spawn, spawnSync } from "node:child_process";
import { existsSync } from "node:fs";
import { dirname, delimiter, join } from "node:path";
import { fileURLToPath } from "node:url";

const Root = join(dirname(fileURLToPath(import.meta.url)), "..");
const Port = process.env.LiveReloadPort ?? "8129";
const Variant = process.env.Variant ?? "Mountain";

const Candidates = [
	join(
		Root,
		"Target",
		"debug",
		process.platform === "win32" ? "Rest.exe" : "Rest",
	),
	join(
		Root,
		"Target",
		"release",
		process.platform === "win32" ? "Rest.exe" : "Rest",
	),
	join(Root, "Target", "debug", "Rest"),
	join(Root, "Target", "release", "Rest"),
];

let Rest = Candidates.find((Candidate) => existsSync(Candidate));

if (!Rest) {
	const Cargo = process.platform === "win32" ? "cargo.exe" : "cargo";
	const Built = spawnSync(Cargo, ["build", "-p", "Rest", "--bin", "Rest"], {
		cwd: Root,
		env: process.env,
		stdio: "inherit",
	});

	if (Built.status !== 0) {
		process.exit(Built.status ?? 1);
	}

	Rest = Candidates.find((Candidate) => existsSync(Candidate));

	if (!Rest) {
		console.error(
			"Rest binary was not produced in Target/debug or Target/release",
		);
		process.exit(1);
	}
}

const Environment = {
	...process.env,
	LiveReloadPort: Port,
	PATH: `${join(Root, "node_modules", ".bin")}${delimiter}${process.env.PATH ?? ""}`,
	TauriDev: "true",
	Variant,
};

const Child = spawn(
	Rest,
	["Watch", "--Live", "--Port", Port, "--Variant", Variant],
	{
		cwd: Root,
		env: Environment,
		stdio: "inherit",
	},
);

Child.on("exit", (Code, Signal) => {
	if (Signal) {
		process.kill(process.pid, Signal);
		return;
	}

	process.exit(Code ?? 1);
});

for (const Signal of ["SIGINT", "SIGTERM"]) {
	process.on(Signal, () => {
		Child.kill(Signal);
	});
}
