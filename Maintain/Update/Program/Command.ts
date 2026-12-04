/**
 * Maintain/Update/Program/Command.ts - run a child process, report it.
 *
 * Every external tool the pass uses (cargo, ncu, pnpm, uv) goes through here
 * so the run has one place that decides cwd, environment and what counts as
 * failure. Nothing is shell-interpolated: an argument is an argument.
 */

import { spawn } from "node:child_process";

export interface Result {
	code: number;
	stdout: string;
	stderr: string;
}

export interface Options {
	cwd?: string;
	timeout?: number;
	env?: Record<string, string>;
	/** Stream to the parent's stdio instead of capturing (long installs). */
	inherit?: boolean;
}

export const Run = (
	Command: string,
	Args: string[],
	Options: Options = {},
): Promise<Result> =>
	new Promise((Resolve, Reject) => {
		const Child = spawn(Command, Args, {
			cwd: Options.cwd,
			env: { ...process.env, ...Options.env },
			stdio:
				Options.inherit === true
					? "inherit"
					: ["ignore", "pipe", "pipe"],
		});
		let Stdout = "";
		let Stderr = "";
		let Timer: ReturnType<typeof setTimeout> | undefined;
		if (Options.timeout !== undefined) {
			Timer = setTimeout(() => {
				Child.kill("SIGTERM");
			}, Options.timeout * 1000);
		}
		Child.stdout?.on("data", (Chunk: Buffer) => {
			Stdout += Chunk.toString();
		});
		Child.stderr?.on("data", (Chunk: Buffer) => {
			Stderr += Chunk.toString();
		});
		Child.on("error", (Problem) => {
			if (Timer !== undefined) {
				clearTimeout(Timer);
			}
			Reject(Problem);
		});
		Child.on("close", (Code) => {
			if (Timer !== undefined) {
				clearTimeout(Timer);
			}
			Resolve({ code: Code ?? 1, stdout: Stdout, stderr: Stderr });
		});
	});

/** True when the binary resolves on PATH. */
export const Has = async (Command: string): Promise<boolean> => {
	const Probe = process.platform === "win32" ? "where" : "which";
	try {
		const Result = await Run(Probe, [Command]);
		return Result.code === 0;
	} catch {
		return false;
	}
};

export const Version = async (
	Command: string,
	Args: string[] = ["--version"],
): Promise<string> => {
	try {
		const Result = await Run(Command, Args);
		return Result.stdout.trim().split("\n")[0] ?? "";
	} catch {
		return "";
	}
};

/** Format a command the way a maintainer would type it. */
export const Quote = (Command: string, Args: string[]): string =>
	[Command, ...Args]
		.map((Part) =>
			/^[A-Za-z0-9_@%+=:,./\-]+$/.test(Part) ? Part : `'${Part}'`,
		)
		.join(" ");
