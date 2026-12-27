/**
 * # Script/Test/lib/browser-repl.mjs: Mountain DebugREPL client for the Tauri lane
 *
 * ## Contract
 *
 * - `ReplClient.connect({ host, port, timeoutMs })`: line-based loopback TCP
 *   client for Mountain's DebugREPL (wire contract: one non-empty request line
 *   -> exactly one reply line; `ok ...` / `ok <json>` / `err <json>`).
 * - `parseReplReply(reply) -> { ok, value?, payload?, error? }`: decodes the
 *   reply; for `ok {"id":N,"value":...,"undefined":false}` the value is the
 *   evaluated JS result.
 * - `evalInWebView(client, js, timeoutMs)`: sends the structured
 *   `{"form":"eval","js":"...","timeout_ms":N}` request and returns the
 *   awaited value. DebugREPL compiles expressions with an async function
 *   constructor and awaits them, so `import(...).then(...)` and
 *   `__LAND_TEST__.run(...)` both resolve to their values.
 * - `loadBridge(client, bridgeUrl)`: imports the staged `bridge.js` into the
 *   live workbench page and checks it exposes `run`.
 * - `runModuleViaRepl(client, moduleId, runnerOptions, { runTimeout })`: runs
 *   one module through `__LAND_TEST__.run` and returns the raw host report.
 *
 * ## Limits
 *
 * - Does not launch, stop or connect to a browser/CDP; the target Mountain
 *   build must be running with the `DebugREPL` feature and `DebugREPL=1`.
 * - Requests are sequential (one pending reply). A timed-out request leaves a
 *   possible late reply; the lane abandons the connection after a timeout.
 */

import net from "node:net";

export class ReplClient {
	/**
	 * @param {{ host?: string, port?: number, timeoutMs?: number }} [options]
	 */
	constructor(options = {}) {
		this.host = options.host ?? "127.0.0.1";
		this.port = options.port ?? 5051;
		this.connectTimeoutMs = options.timeoutMs ?? 5000;
		this.socket = null;
		this.connected = false;
		this.buffer = "";
		this.pending = null;
	}

	/**
	 * @param {{ host?: string, port?: number, timeoutMs?: number }} [options]
	 * @returns {Promise<ReplClient>}
	 */
	static async connect(options = {}) {
		const client = new ReplClient(options);

		await client.open();

		return client;
	}

	/** @returns {Promise<ReplClient>} */
	open() {
		return new Promise((resolve, reject) => {
			const socket = net.connect({
				host: this.host,
				port: this.port,
			});

			this.socket = socket;
			socket.setEncoding("utf8");
			socket.setNoDelay(true);

			let settled = false;
			const timer = setTimeout(() => {
				if (settled) {
					return;
				}

				settled = true;
				socket.destroy();
				reject(
					new Error(
						`timed out after ${this.connectTimeoutMs}ms connecting to DebugREPL at ${this.host}:${this.port}`,
					),
				);
			}, this.connectTimeoutMs);

			socket.once("connect", () => {
				if (settled) {
					return;
				}

				settled = true;
				clearTimeout(timer);
				this.connected = true;
				resolve(this);
			});

			socket.on("data", (chunk) => {
				this.buffer += chunk;

				let newline;

				while ((newline = this.buffer.indexOf("\n")) >= 0) {
					const line = this.buffer
						.slice(0, newline)
						.replace(/\r$/, "");

					this.buffer = this.buffer.slice(newline + 1);

					const pending = this.pending;

					if (pending) {
						this.pending = null;
						clearTimeout(pending.timer);
						pending.resolve(line);
					}
				}
			});

			socket.on("error", (error) => {
				if (!settled) {
					settled = true;
					clearTimeout(timer);
					reject(
						new Error(
							`cannot connect to DebugREPL at ${this.host}:${this.port} (${error.code ?? error.message}). Launch a Mountain build compiled with the DebugREPL feature and DebugREPL=1 (optionally DebugREPLPort=<port>), or pass --port / LAND_REPL_PORT.`,
						),
					);
					return;
				}

				const pending = this.pending;

				if (pending) {
					this.pending = null;
					clearTimeout(pending.timer);
					pending.reject(
						new Error(
							`DebugREPL connection error: ${error.message}`,
						),
					);
				}
			});

			socket.on("close", () => {
				this.connected = false;

				const pending = this.pending;

				if (pending) {
					this.pending = null;
					clearTimeout(pending.timer);
					pending.reject(
						new Error(
							"DebugREPL closed the connection before replying",
						),
					);
				}
			});
		});
	}

	/**
	 * @param {string} line
	 * @param {number} [timeoutMs]
	 * @returns {Promise<string>}
	 */
	request(line, timeoutMs = 5000) {
		if (!this.socket || !this.connected) {
			return Promise.reject(new Error("DebugREPL is not connected"));
		}

		if (this.pending) {
			return Promise.reject(
				new Error("DebugREPL client is already waiting for a reply"),
			);
		}

		return new Promise((resolve, reject) => {
			const timer = setTimeout(() => {
				if (this.pending) {
					this.pending = null;
					reject(
						new Error(
							`timed out after ${timeoutMs}ms waiting for a DebugREPL reply`,
						),
					);
				}
			}, timeoutMs);

			this.pending = { reject, resolve, timer };

			try {
				this.socket.write(`${line}\n`);
			} catch (error) {
				this.pending = null;
				clearTimeout(timer);
				reject(
					error instanceof Error ? error : new Error(String(error)),
				);
			}
		});
	}

	close() {
		this.connected = false;

		try {
			this.socket?.destroy();
		} catch {
			// ignore
		}

		const pending = this.pending;

		if (pending) {
			this.pending = null;
			clearTimeout(pending.timer);
			pending.reject(new Error("DebugREPL client closed"));
		}
	}
}

/**
 * Decode one DebugREPL reply line.
 *
 * @param {unknown} reply
 * @returns {{ ok: true, value?: any, payload?: any } | { ok: false, error: string }}
 */
export function parseReplReply(reply) {
	if (typeof reply !== "string") {
		return { error: `unexpected reply: ${String(reply)}`, ok: false };
	}

	const text = reply.trim();

	if (text === "ok") {
		return { ok: true, value: null };
	}

	if (text.startsWith("ok ")) {
		const body = text.slice(3).trim();

		try {
			const payload = JSON.parse(body);

			if (
				payload &&
				typeof payload === "object" &&
				!Array.isArray(payload)
			) {
				return {
					ok: true,
					payload,
					value: "value" in payload ? payload.value : payload,
				};
			}

			return { ok: true, payload, value: payload };
		} catch {
			return { ok: true, value: body };
		}
	}

	return { error: text.length > 0 ? text : "empty reply", ok: false };
}

/**
 * Evaluate JS in the live WebView and return the awaited value.
 *
 * @param {ReplClient} client
 * @param {string} js
 * @param {number} [timeoutMs]
 * @returns {Promise<any>}
 */
export async function evalInWebView(client, js, timeoutMs = 15000) {
	const line = JSON.stringify({
		form: "eval",
		js,
		timeout_ms: timeoutMs,
	});
	const reply = await client.request(line, timeoutMs + 2000);
	const parsed = parseReplReply(reply);

	if (!parsed.ok) {
		throw new Error(`DebugREPL eval failed: ${parsed.error}`);
	}

	if (parsed.payload && parsed.payload.ok === false) {
		throw new Error(
			`webview eval error: ${parsed.payload.error ?? "unknown error"}`,
		);
	}

	return parsed.value;
}

/**
 * Import the staged bridge into the workbench main world.
 *
 * @param {ReplClient} client
 * @param {string} bridgeUrl
 * @returns {Promise<void>}
 */
export async function loadBridge(client, bridgeUrl) {
	const js = `import(${JSON.stringify(bridgeUrl)}).then((m) => typeof m.run)`;
	const value = await evalInWebView(client, js, 15000);

	if (value !== "function") {
		throw new Error(
			`bridge did not load from ${bridgeUrl} (got ${JSON.stringify(value)}; is vs/land-test staged in the running package?)`,
		);
	}
}

/**
 * Run one module through the workbench bridge.
 *
 * @param {ReplClient} client
 * @param {string} moduleId
 * @param {Record<string, unknown>} runnerOptions
 * @param {{ runTimeout?: number }} [options]
 * @returns {Promise<Record<string, any>>}
 */
export async function runModuleViaRepl(
	client,
	moduleId,
	runnerOptions = {},
	options = {},
) {
	const runTimeout = Math.max(1000, Number(options.runTimeout) || 60000);
	const js = `globalThis.__LAND_TEST__.run(${JSON.stringify(moduleId)}, ${JSON.stringify(runnerOptions)})`;
	const value = await evalInWebView(client, js, runTimeout + 15000);

	if (!value || typeof value !== "object") {
		throw new Error(
			`workbench bridge returned no report for ${moduleId} (got ${JSON.stringify(value)})`,
		);
	}

	return value;
}
