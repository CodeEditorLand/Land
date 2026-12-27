/**
 * Minimal JS runtime harness for the vendored Tauri `ipc-protocol.js`.
 *
 * Static checks (build.rs script tracking, placeholder counts, OXC parse of
 * the template/core/bundle scripts) live in the Rust gate
 * `Maintain Tools TauriScripts` (Tools::TauriScripts). This test is the only
 * remaining JavaScript here because it genuinely executes the substituted
 * script and observes its transport lifecycle.
 */
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { test } from "node:test";
import { fileURLToPath } from "node:url";
import vm from "node:vm";

const RepoRoot = join(dirname(fileURLToPath(import.meta.url)), "..", "..", "..");
const ScriptsDir = join(
	RepoRoot,
	"Dependency/Tauri/Dependency/Tauri/crates/tauri/scripts",
);

const ProcessFn = readFileSync(join(ScriptsDir, "process-ipc-message-fn.js"), "utf8");
const IpcSource = readFileSync(join(ScriptsDir, "ipc-protocol.js"), "utf8")
	.replace("__RAW_process_ipc_message_fn__", () => ProcessFn)
	.replace("__TEMPLATE_invoke_key__", () => JSON.stringify("invoke-key"))
	.replace("__TEMPLATE_os_name__", () => JSON.stringify("windows"))
	.replace("__TEMPLATE_fetch_channel_data_command__", () =>
		JSON.stringify("plugin:__TAURI_CHANNEL__|fetch"),
	);

const Tick = () => new Promise((Resolve) => setImmediate(Resolve));

const MakeEnv = (Options = {}) => {
	const Listeners = {};
	const Events = [];
	const Warnings = [];
	const State = { FetchCalls: 0 };
	const Env = {
		Headers,
		console: {
			warn: (...Args) => Warnings.push(Args),
			debug() {},
			error: (...Args) => Events.push(["error", ...Args]),
		},
		fetch: Options.fetch
			? (...Args) => {
					State.FetchCalls++;
					return Options.fetch(...Args);
				}
			: () => {
					throw new Error("fetch not stubbed");
				},
		location: { protocol: Options.protocol ?? "http:" },
		setTimeout,
	};
	Env.window = {
		__TAURI_INTERNALS__: {
			convertFileSrc: (Cmd, Protocol) =>
				`http://${Protocol}.localhost/${encodeURIComponent(Cmd)}`,
			runCallback: (Id, Data) => Events.push(["callback", Id, Data]),
		},
		addEventListener: (Name, Fn) => {
			(Listeners[Name] ||= []).push(Fn);
		},
		ipc: {
			postMessage: (Data) =>
				Events.push(["postMessage", JSON.parse(Data)]),
		},
		location: Env.location,
	};
	Env.window.window = Env.window;
	Env.window.Headers = Headers;
	Env.window.console = Env.console;
	Env.window.fetch = Env.fetch;
	Env.window.setTimeout = setTimeout;
	const Dispatch = (Name, Event) => {
		for (const Fn of Listeners[Name] || []) Fn(Event || {});
	};
	const Run = () => vm.runInNewContext(IpcSource, Env.window);
	const Send = (Cmd = "test", Payload = { a: 1 }) =>
		Env.window.__TAURI_INTERNALS__.postMessage({
			callback: 11,
			cmd: Cmd,
			error: 22,
			options: undefined,
			payload: Payload,
		});
	return { Dispatch, Env, Events, Run, Send, State, Warnings };
};

const Deferred = () => {
	let Resolve;
	let Reject;
	const PromiseValue = new Promise((Res, Rej) => {
		Resolve = Res;
		Reject = Rej;
	});
	return { Promise: PromiseValue, Reject, Resolve };
};

const OkResponse = (Payload) => ({
	headers: new Headers({
		"Tauri-Response": "ok",
		"content-type": "application/json",
	}),
	json: async () => Payload,
});

test("A healthy fetch resolves callback", async () => {
	const E = MakeEnv({ fetch: async () => OkResponse({ ok: true }) });
	E.Run();
	E.Send();
	await Tick();
	await Tick();
	assert.ok(
		E.Events.some(
			(X) => X[0] === "callback" && X[1] === 11 && X[2].ok === true,
		) &&
			E.Warnings.length === 0 &&
			!E.Events.some((X) => X[0] === "postMessage"),
	);
});

test("B teardown abort is silent and not replayed", async () => {
	const D = Deferred();
	const E = MakeEnv({ fetch: () => D.Promise });
	E.Run();
	E.Send("plugin:__TAURI_CHANNEL__|fetch");
	E.Dispatch("pagehide", { persisted: false });
	D.Reject(new TypeError("Failed to fetch"));
	await Tick();
	await Tick();
	assert.ok(
		E.Warnings.length === 0 &&
			!E.Events.some((X) => X[0] === "postMessage") &&
			!E.Events.some((X) => X[0] === "callback"),
	);
});

test("C genuine failure warns once", async () => {
	let Calls = 0;
	const E = MakeEnv({
		fetch: () => {
			Calls++;
			return Promise.reject(new TypeError("Failed to fetch"));
		},
	});
	E.Run();
	E.Send("first");
	await Tick();
	await Tick();
	E.Send("second");
	await Tick();
	const Posted = E.Events.filter((X) => X[0] === "postMessage").map(
		(X) => X[1],
	);
	assert.equal(E.Warnings.length, 1);
	assert.ok(
		String(E.Warnings[0][0]).startsWith("IPC custom protocol failed"),
	);
	assert.equal(Calls, 1);
	assert.equal(Posted.length, 2);
});

test("C fallback replays first call and switches transport", async () => {
	let Calls = 0;
	const E = MakeEnv({
		fetch: () => {
			Calls++;
			return Promise.reject(new TypeError("Failed to fetch"));
		},
	});
	E.Run();
	E.Send("first");
	await Tick();
	await Tick();
	E.Send("second");
	await Tick();
	const Posted = E.Events.filter((X) => X[0] === "postMessage").map(
		(X) => X[1],
	);
	assert.ok(
		Calls === 1 &&
			Posted.length === 2 &&
			Posted[0].cmd === "first" &&
			Posted[0].options.customProtocolIpcBlocked === true &&
			Posted[1].cmd === "second" &&
			Posted[1].options.customProtocolIpcBlocked === true,
	);
});

test("D https uses postMessage directly for all commands", async () => {
	let Calls = 0;
	const E = MakeEnv({
		fetch: () => {
			Calls++;
			return Promise.reject(new TypeError("should not fetch"));
		},
		protocol: "https:",
	});
	E.Run();
	E.Send("https-cmd");
	E.Send("plugin:__TAURI_CHANNEL__|fetch");
	await Tick();
	const Posted = E.Events.filter((X) => X[0] === "postMessage").map(
		(X) => X[1],
	);
	assert.ok(
		Calls === 0 &&
			E.Warnings.length === 0 &&
			Posted.length === 2 &&
			Posted.every(
				(X) => X.options.customProtocolIpcBlocked === false,
			),
	);
});

test("E duplicate injection is idempotent", async () => {
	const E = MakeEnv({ protocol: "https:" });
	E.Run();
	const First = E.Env.window.__TAURI_INTERNALS__.postMessage;
	assert.doesNotThrow(() => E.Run());
	E.Send("once");
	const Posted = E.Events.filter((X) => X[0] === "postMessage");
	assert.ok(
		E.Env.window.__TAURI_INTERNALS__.postMessage === First &&
			Posted.length === 1,
	);
});

test("F Land force flag uses postMessage", async () => {
	let Calls = 0;
	const E = MakeEnv({
		fetch: () => {
			Calls++;
			return Promise.reject(new TypeError("should not fetch"));
		},
	});
	E.Run();
	E.Env.window.__LAND_FORCE_POSTMESSAGE_IPC__ = true;
	E.Send("unlisten");
	await Tick();
	const Posted = E.Events.filter((X) => X[0] === "postMessage");
	assert.ok(
		Calls === 0 &&
			E.Warnings.length === 0 &&
			Posted.length === 1 &&
			Posted[0][1].cmd === "unlisten",
	);
});

test("G response after pagehide is ignored", async () => {
	const D = Deferred();
	const E = MakeEnv({ fetch: () => D.Promise });
	E.Run();
	E.Send("late");
	E.Dispatch("pagehide", { persisted: false });
	D.Resolve(OkResponse({ late: true }));
	await Tick();
	await Tick();
	assert.ok(
		E.Warnings.length === 0 &&
			!E.Events.some((X) => X[0] === "callback") &&
			!E.Events.some((X) => X[0] === "postMessage"),
	);
});

test("H pageshow persisted resets lifecycle", async () => {
	let Calls = 0;
	const E = MakeEnv({
		fetch: async () => {
			Calls++;
			return OkResponse({ restored: true });
		},
	});
	E.Run();
	E.Dispatch("pagehide", { persisted: true });
	E.Dispatch("pageshow", { persisted: true });
	E.Send("after-restore");
	await Tick();
	await Tick();
	assert.ok(
		Calls === 1 &&
			E.Events.some(
				(X) => X[0] === "callback" && X[2].restored === true,
			) &&
			E.Warnings.length === 0,
	);
});
