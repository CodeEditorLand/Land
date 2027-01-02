import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import test from "node:test";
import { fileURLToPath } from "node:url";

import MergeUserEnvironment from "../../../Element/Wind/Source/Function/Install/Function/MergeUserEnvironment.ts";

const Root = path.resolve(
	path.dirname(fileURLToPath(import.meta.url)),
	"../../..",
);

const Read = (Relative) => fs.readFileSync(path.join(Root, Relative), "utf8");

const ReadTree = (Relative) =>
	fs
		.readdirSync(path.join(Root, Relative), { withFileTypes: true })
		.map((Entry) =>
			Entry.isDirectory()
				? ReadTree(path.join(Relative, Entry.name))
				: Read(path.join(Relative, Entry.name)),
		)
		.join("\n");

const FullPath =
	"C:\\WINDOWS\\System32\\WindowsPowerShell\\v1.0;C:\\Windows\\System32;C:\\Windows";

const ReducedPath =
	"C:\\Windows\\System32;C:\\Windows;C:\\Windows\\System32\\Wbem";

/**
 * Case-insensitive "last write wins" environment map, mirroring
 * `portable-pty` 0.9.0 `CommandBuilder::env` on Windows (it lowercases keys
 * into a BTreeMap and keeps the preferred spelling of the last write).
 */
function CreateWindowsCommandEnvironment() {
	const Entries = new Map();
	return {
		Set(Key, Value) {
			Entries.set(Key.toLowerCase(), { Key, Value });
		},
		Effective(Key) {
			return Entries.get(Key.toLowerCase());
		},
		Entries,
	};
}

/**
 * Fixed Mountain provider merge: case-insensitive replacement on Windows.
 */
function SetEnvironmentVariable(Environment, Key, Value, IsWindowsHost) {
	if (IsWindowsHost) {
		for (const Existing of [...Environment.keys()]) {
			if (
				Existing !== Key &&
				Existing.toLowerCase() === Key.toLowerCase()
			) {
				Environment.delete(Existing);
			}
		}
	}
	Environment.set(Key, Value);
}

test("Windows host Path replaces the fallback PATH in the Wind user environment", () => {
	const Defaults = {
		HOME: "C:\\Users\\tester",
		PATH: ReducedPath,
		USER: "tester",
		VSCODE_DEV: "true",
	};
	const Host = { Path: FullPath, USERPROFILE: "C:\\Users\\tester" };

	const Merged = MergeUserEnvironment(Defaults, Host, true);

	assert.equal(Merged.Path, FullPath);
	assert.equal("PATH" in Merged, false);
	assert.equal(Merged.USERPROFILE, "C:\\Users\\tester");
	assert.deepEqual(
		Object.keys(Merged).filter((Key) => Key.toLowerCase() === "path"),
		["Path"],
	);
});

test("CreateProcess-style normalization collapses case-variant host keys on Windows", () => {
	const Normalized = MergeUserEnvironment(
		{},
		{ PATH: ReducedPath, Path: FullPath, TERM_PROGRAM: "vscode" },
		true,
	);

	assert.deepEqual(Normalized, { Path: FullPath, TERM_PROGRAM: "vscode" });
	assert.equal(Object.keys(Normalized).length, 2);
});

test("POSIX keeps case-sensitive keys and overwrites identical spellings", () => {
	const Merged = MergeUserEnvironment(
		{ HOME: "/home/tester", PATH: "/usr/bin:/bin" },
		{ PATH: "/opt/bin:/usr/bin:/bin", path: "/distinct" },
		false,
	);

	assert.deepEqual(Merged, {
		HOME: "/home/tester",
		PATH: "/opt/bin:/usr/bin:/bin",
		path: "/distinct",
	});
});

test("Windows degraded fallback PATH resolves powershell", () => {
	const SafeConfiguration = Read(
		"Element/Wind/Source/Function/Install/Function/SafeConfiguration.ts",
	);
	const ResolveConfiguration = Read(
		"Element/Wind/Source/Function/Install/Function/ResolveConfiguration.ts",
	);

	for (const Source of [SafeConfiguration, ResolveConfiguration]) {
		assert.match(
			Source,
			/WindowsPowerShell\\\\v1\.0|WindowsPowerShell\\v1\.0/,
			"fallback Windows PATH must include the WindowsPowerShell directory",
		);
	}
});

test("terminal environment pipeline yields the full PATH deterministically", () => {
	// Wind: defaults overlaid by the Mountain host environment.
	const UserEnvironment = MergeUserEnvironment(
		{ HOME: "C:\\Users\\tester", PATH: ReducedPath, USER: "tester" },
		{ Path: FullPath },
		true,
	);

	// Workbench: shellLaunchConfig.env = {} plus baseEnv = shellEnv().
	const TerminalEnvironment = { ...UserEnvironment, TERM_PROGRAM: "vscode" };

	// Mountain: inherited env merged with launch env, case-insensitively.
	const Merged = new Map();
	SetEnvironmentVariable(Merged, "Path", FullPath, true);
	for (const [Key, Value] of Object.entries(TerminalEnvironment)) {
		SetEnvironmentVariable(Merged, Key, Value, true);
	}

	const PathKeys = [...Merged.keys()].filter(
		(Key) => Key.toLowerCase() === "path",
	);
	assert.deepEqual(PathKeys, ["Path"]);

	// portable-pty: Command.env applied in sorted deterministic order.
	const Command = CreateWindowsCommandEnvironment();
	for (const Key of [...Merged.keys()].sort()) {
		Command.Set(Key, Merged.get(Key));
	}

	assert.deepEqual(Command.Effective("Path"), {
		Key: "Path",
		Value: FullPath,
	});
	assert.equal(Command.Entries.size, Merged.size);

	// Premise check: with both case variants present the effective PATH
	// depends on write order, which is exactly what the fix removes.
	const Legacy = CreateWindowsCommandEnvironment();
	Legacy.Set("Path", FullPath);
	Legacy.Set("PATH", ReducedPath);
	assert.equal(Legacy.Effective("path").Value, ReducedPath);
	const LegacyReversed = CreateWindowsCommandEnvironment();
	LegacyReversed.Set("PATH", ReducedPath);
	LegacyReversed.Set("Path", FullPath);
	assert.equal(LegacyReversed.Effective("path").Value, FullPath);
});

test("source fixes stay in place", () => {
	const ResolveConfiguration = Read(
		"Element/Wind/Source/Function/Install/Function/ResolveConfiguration.ts",
	);
	assert.match(
		ResolveConfiguration,
		/import MergeUserEnvironment from "\.\/MergeUserEnvironment\.js";/,
	);
	assert.match(
		ResolveConfiguration,
		/const UserEnvironment = MergeUserEnvironment\(/,
	);
	assert.doesNotMatch(
		ResolveConfiguration,
		/\.\.\.\(HostProcess\.userEnv \?\? \{\}\)/,
		"host userEnv must not be raw-spread over the fallback PATH",
	);

	const CreateProcess = Read(
		"Element/Wind/Source/Function/Install/Function/CreateProcess/CreateProcess.ts",
	);
	assert.match(CreateProcess, /MergeUserEnvironment\(/);
	assert.match(CreateProcess, /Platform === "win32"/);

	const Provider = [
		Read(
			"Element/Mountain/Configuration/Source/Environment/Runtime/TerminalProvider/Contract/ImplTerminalProvider.rs",
		),
		ReadTree(
			"Element/Mountain/Configuration/Source/Environment/Runtime/TerminalProvider/Contract/ImplTerminalProvider",
		),
	].join("\n");
	const TerminalEnvironment = Read(
		"Element/Common/Configuration/Source/Terminal/Environment.rs",
	);
	assert.match(TerminalEnvironment, /pub fn Set\(/);
	assert.match(TerminalEnvironment, /pub fn Remove\(/);
	assert.match(TerminalEnvironment, /eq_ignore_ascii_case/);
	assert.match(Provider, /EnvironmentNames\.sort_unstable\(\)/);
	assert.doesNotMatch(
		Provider,
		/for \(Key, Val\) in &MergedEnvironment \{/,
		"Command.env must not iterate the randomized HashMap directly",
	);
	assert.doesNotMatch(Provider, /MergedEnvironment\.insert\("TERM_PROGRAM"/);

	const CreateProcessHandler = Read(
		"Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/Native/Terminal/LocalPTY/LocalPTYCreateProcess.rs",
	);
	assert.match(CreateProcessHandler, /fn InsertEnvironmentEntry\(/);
	assert.match(CreateProcessHandler, /eq_ignore_ascii_case/);
});
