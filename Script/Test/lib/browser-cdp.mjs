/**
 * # Script/Test/lib/browser-cdp.mjs: headless Chromium (Edge/Chrome/Brave) via raw CDP
 *
 * ## Contract
 *
 * - `browserCandidates(env, platform?)`: installed Chromium-family browser
 *   paths, in preference order (Edge, Chrome, Chromium, Brave). Overridable
 *   with `LAND_TEST_BROWSER` / `--browser`.
 * - `findBrowser({ explicit?, env?, platform?, exists? })`: first existing
 *   candidate, or `null`. No browser is downloaded or launched by discovery.
 * - `launchHeadlessBrowser({ browserPath, env? })`: spawns the browser with
 *   `--headless=new --remote-debugging-port=0 --user-data-dir=<temp>` (no
 *   window, no focus), waits for `DevToolsActivePort`, connects to the page
 *   target with Node's built-in WebSocket (no Playwright dependency), and
 *   returns a session `{ pid, port, send(method, params, timeoutMs),
 *   close() }`.
 * - `runModuleInBrowser(session, baseURL, moduleID, runnerOptions, opts)`:
 *   navigates a fresh harness page (`/vs/land-test/harness.html?run=<nonce>`)
 *   so Mocha/module state is clean, waits for `__LAND_TEST_RUN__`, evaluates
 *   `__LAND_TEST_RUN__(moduleID, runnerOptions)` with `awaitPromise`, and
 *   returns the harness report object. Throws only for host/navigation
 *   errors; test failures are inside the report.
 *
 * ## Limits
 *
 * - Requires Node's global `WebSocket`/`fetch` (Node >= 22; the repo requires
 *   Node >= 24 for upstream tests) and a Chromium-family browser that supports
 *   `--headless=new` and `--remote-debugging-port=0`.
 * - One page target, one module at a time. A timed-out module leaves the page
 *   busy; the lane closes and relaunches the browser before the next module.
 * - Firefox/WebKit are not driven here (no CDP).
 */

import { spawn, spawnSync } from "node:child_process";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";

/**
 * @param {number} ms
 * @returns {Promise<void>}
 */
function sleep(ms) {
	return new Promise((resolve) => setTimeout(resolve, ms));
}

/**
 * Candidate browser executable paths for the current platform.
 *
 * @param {Record<string, string | undefined>} [env]
 * @param {string} [platform]
 * @returns {string[]}
 */
export function browserCandidates(
	env = process.env,
	platform = process.platform,
) {
	/** @type {string[]} */
	const candidates = [];
	const push = (...paths) => {
		for (const each of paths) {
			if (each && !candidates.includes(each)) {
				candidates.push(each);
			}
		}
	};

	for (const variable of ["LAND_TEST_BROWSER", "CHROME_PATH", "EDGE_PATH"]) {
		const value = env[variable];

		if (typeof value === "string" && value.trim().length > 0) {
			push(value.trim());
		}
	}

	if (platform === "win32") {
		const programFiles = env.ProgramFiles ?? "C:\\Program Files";
		const programFilesX86 =
			env["ProgramFiles(x86)"] ?? "C:\\Program Files (x86)";
		const localAppData = env.LOCALAPPDATA ?? "";

		push(
			path.join(
				programFilesX86,
				"Microsoft",
				"Edge",
				"Application",
				"msedge.exe",
			),
			path.join(
				programFiles,
				"Microsoft",
				"Edge",
				"Application",
				"msedge.exe",
			),
			path.join(
				localAppData,
				"Microsoft",
				"Edge",
				"Application",
				"msedge.exe",
			),
			path.join(
				programFiles,
				"Google",
				"Chrome",
				"Application",
				"chrome.exe",
			),
			path.join(
				programFilesX86,
				"Google",
				"Chrome",
				"Application",
				"chrome.exe",
			),
			path.join(
				localAppData,
				"Google",
				"Chrome",
				"Application",
				"chrome.exe",
			),
			path.join(programFiles, "Chromium", "Application", "chrome.exe"),
			path.join(programFilesX86, "Chromium", "Application", "chrome.exe"),
			path.join(
				programFiles,
				"BraveSoftware",
				"Brave-Browser",
				"Application",
				"brave.exe",
			),
			path.join(
				programFiles,
				"BraveSoftware",
				"Brave-Browser-Nightly",
				"Application",
				"brave.exe",
			),
			path.join(
				programFilesX86,
				"BraveSoftware",
				"Brave-Browser",
				"Application",
				"brave.exe",
			),
			path.join(
				localAppData,
				"BraveSoftware",
				"Brave-Browser",
				"Application",
				"brave.exe",
			),
			path.join(
				localAppData,
				"BraveSoftware",
				"Brave-Browser-Nightly",
				"Application",
				"brave.exe",
			),
		);
	} else if (platform === "darwin") {
		push(
			"/Applications/Microsoft Edge.app/Contents/MacOS/Microsoft Edge",
			"/Applications/Google Chrome.app/Contents/MacOS/Google Chrome",
			"/Applications/Chromium.app/Contents/MacOS/Chromium",
			"/Applications/Brave Browser.app/Contents/MacOS/Brave Browser",
		);
	} else {
		push(
			"/usr/bin/microsoft-edge",
			"/usr/bin/microsoft-edge-stable",
			"/usr/bin/google-chrome",
			"/usr/bin/google-chrome-stable",
			"/usr/bin/chromium",
			"/usr/bin/chromium-browser",
			"/usr/bin/brave-browser",
		);
	}

	return candidates;
}

/**
 * First existing installed browser, or null.
 *
 * @param {{ explicit?: string | null, env?: Record<string, string | undefined>, platform?: string, exists?: (file: string) => boolean }} [options]
 * @returns {string | null}
 */
export function findBrowser(options = {}) {
	const {
		explicit = null,
		env = process.env,
		platform = process.platform,
		exists = (file) => fs.existsSync(file),
	} = options;

	if (typeof explicit === "string" && explicit.trim().length > 0) {
		return exists(explicit.trim()) ? explicit.trim() : null;
	}

	for (const candidate of browserCandidates(env, platform)) {
		if (exists(candidate)) {
			return candidate;
		}
	}

	return null;
}

/**
 * @param {string} port
 * @returns {Promise<any>}
 */
async function fetchJSON(url) {
	const response = await fetch(url);

	if (!response.ok) {
		throw new Error(`${url}: ${response.status}`);
	}

	return response.json();
}

/**
 * A minimal CDP connection over Node's built-in WebSocket.
 */
class CdpConnection {
	/**
	 * @param {string} url
	 */
	constructor(url) {
		this.url = url;
		this.nextID = 1;
		/** @type {Map<number, { resolve: (value: any) => void, reject: (error: Error) => void, timer: NodeJS.Timeout }>} */
		this.pending = new Map();
		this.closed = false;
		/** @type {WebSocket} */
		this.socket = null;
	}

	/**
	 * @param {number} timeoutMs
	 * @returns {Promise<CdpConnection>}
	 */
	static connect(url, timeoutMs = 10000) {
		if (typeof WebSocket !== "function") {
			return Promise.reject(
				new Error(
					"global WebSocket is unavailable: the browser lane needs Node.js >= 22 (this repo requires Node >= 24)",
				),
			);
		}

		return new Promise((resolve, reject) => {
			const connection = new CdpConnection(url);
			let opened = false;
			const timer = setTimeout(() => {
				if (!opened) {
					try {
						connection.socket?.close();
					} catch {
						// ignore
					}

					reject(
						new Error(
							`timed out after ${timeoutMs}ms connecting to browser CDP at ${url}`,
						),
					);
				}
			}, timeoutMs);

			const socket = new WebSocket(url);
			connection.socket = socket;

			socket.addEventListener("open", () => {
				opened = true;
				clearTimeout(timer);
				resolve(connection);
			});

			socket.addEventListener("message", (event) => {
				let message;

				try {
					message = JSON.parse(String(event.data));
				} catch {
					return;
				}

				if (typeof message.id !== "number") {
					return;
				}

				const entry = connection.pending.get(message.id);

				if (!entry) {
					return;
				}

				connection.pending.delete(message.id);
				clearTimeout(entry.timer);

				if (message.error) {
					entry.reject(
						new Error(
							`CDP ${message.error.message ?? JSON.stringify(message.error)}${message.error.data ? ` (${message.error.data})` : ""}`,
						),
					);
				} else {
					entry.resolve(message.result ?? {});
				}
			});

			socket.addEventListener("close", () => {
				connection.closed = true;
				clearTimeout(timer);

				for (const entry of connection.pending.values()) {
					clearTimeout(entry.timer);
					entry.reject(new Error("browser CDP connection closed"));
				}

				connection.pending.clear();

				if (!opened) {
					reject(
						new Error(
							`browser CDP connection to ${url} closed before opening`,
						),
					);
				}
			});

			socket.addEventListener("error", () => {
				if (!opened) {
					clearTimeout(timer);
					reject(
						new Error(`cannot connect to browser CDP at ${url}`),
					);
				}
			});
		});
	}

	/**
	 * @param {string} method
	 * @param {Record<string, unknown>} [params]
	 * @param {number} [timeoutMs]
	 * @returns {Promise<any>}
	 */
	send(method, params = {}, timeoutMs = 30000) {
		if (this.closed) {
			return Promise.reject(
				new Error("browser CDP connection is closed"),
			);
		}

		const id = this.nextID++;

		return new Promise((resolve, reject) => {
			const timer = setTimeout(() => {
				this.pending.delete(id);
				reject(
					new Error(`CDP ${method} timed out after ${timeoutMs}ms`),
				);
			}, timeoutMs);

			this.pending.set(id, { reject, resolve, timer });

			try {
				this.socket.send(JSON.stringify({ id, method, params }));
			} catch (error) {
				this.pending.delete(id);
				clearTimeout(timer);
				reject(
					error instanceof Error ? error : new Error(String(error)),
				);
			}
		});
	}

	close() {
		this.closed = true;

		try {
			this.socket?.close();
		} catch {
			// ignore
		}

		for (const entry of this.pending.values()) {
			clearTimeout(entry.timer);
			entry.reject(new Error("browser CDP connection closed"));
		}

		this.pending.clear();
	}
}

/**
 * Launch a headless Chromium-family browser and connect to its first page.
 *
 * @param {{ browserPath: string, env?: Record<string, string | undefined> }} options
 * @returns {Promise<{ pid: number | null, port: number, browserPath: string, send: (method: string, params?: Record<string, unknown>, timeoutMs?: number) => Promise<any>, close: () => Promise<void>, exited: () => boolean }>}
 */
export async function launchHeadlessBrowser(options) {
	const { browserPath } = options;
	const env = options.env ?? process.env;

	if (!fs.existsSync(browserPath)) {
		throw new Error(`browser executable not found: ${browserPath}`);
	}

	const profileDir = fs.mkdtempSync(
		path.join(os.tmpdir(), "land-test-browser-"),
	);
	const args = [
		"--headless=new",
		"--disable-gpu",
		"--no-first-run",
		"--no-default-browser-check",
		"--disable-extensions",
		"--disable-background-networking",
		"--disable-component-update",
		"--disable-sync",
		"--disable-default-apps",
		"--disable-client-side-phishing-detection",
		"--disable-features=Translate,MediaRouter,OptimizationHints,InterestFeedContentSuggestions",
		"--metrics-recording-only",
		"--mute-audio",
		"--hide-scrollbars",
		"--no-service-autorun",
		"--password-store=basic",
		"--use-mock-keychain",
		"--window-size=1280,1024",
		"--remote-debugging-port=0",
		`--user-data-dir=${profileDir}`,
		"about:blank",
	];

	const child = spawn(browserPath, args, {
		env,
		stdio: ["ignore", "ignore", "pipe"],
		windowsHide: true,
	});

	let stderrTail = "";

	child.stderr?.on("data", (chunk) => {
		stderrTail = (stderrTail + String(chunk)).slice(-4000);
	});
	child.stderr?.on("error", () => {});

	const exitPromise = new Promise((resolve) => {
		child.once("exit", (code, signal) => resolve({ code, signal }));
	});

	let port = 0;
	const activePortFile = path.join(profileDir, "DevToolsActivePort");
	const deadline = Date.now() + 20000;

	while (Date.now() < deadline) {
		if (child.exitCode !== null) {
			throw new Error(
				`browser exited before opening its DevTools port (exit ${child.exitCode}): ${stderrTail.trim()}`,
			);
		}

		if (fs.existsSync(activePortFile)) {
			const lines = fs
				.readFileSync(activePortFile, "utf8")
				.trim()
				.split(/\r?\n/);
			const parsed = Number(lines[0]);

			if (Number.isInteger(parsed) && parsed > 0) {
				port = parsed;
				break;
			}
		}

		await sleep(25);
	}

	if (!port) {
		try {
			child.kill();
		} catch {
			// ignore
		}

		fs.rmSync(profileDir, { force: true, recursive: true });

		throw new Error(
			`timed out after 20000ms waiting for ${browserPath} to open a DevTools port: ${stderrTail.trim()}`,
		);
	}

	let page = null;
	const readyDeadline = Date.now() + 15000;

	while (Date.now() < readyDeadline) {
		if (child.exitCode !== null) {
			throw new Error(
				`browser exited before CDP was ready (exit ${child.exitCode}): ${stderrTail.trim()}`,
			);
		}

		try {
			await fetchJSON(`http://127.0.0.1:${port}/json/version`);
			const targets = await fetchJSON(
				`http://127.0.0.1:${port}/json/list`,
			);
			page = targets.find(
				(target) =>
					target.type === "page" && target.webSocketDebuggerUrl,
			);

			if (!page) {
				try {
					const created = await fetch(
						`http://127.0.0.1:${port}/json/new?about:blank`,
						{ method: "PUT" },
					);

					if (created.ok) {
						page = await created.json();
					}
				} catch {
					// retry on next poll
				}
			}

			if (page) {
				break;
			}
		} catch {
			// DevTools HTTP endpoint not up yet
		}

		await sleep(50);
	}

	if (!page) {
		try {
			child.kill();
		} catch {
			// ignore
		}

		fs.rmSync(profileDir, { force: true, recursive: true });

		throw new Error(
			`browser opened DevTools port ${port} but exposed no page target: ${stderrTail.trim()}`,
		);
	}

	const connection = await CdpConnection.connect(page.webSocketDebuggerUrl);

	let closed = false;

	const close = async () => {
		if (closed) {
			return;
		}

		closed = true;

		try {
			await connection.send("Browser.close", {}, 2000);
		} catch {
			// browser may already be gone
		}

		connection.close();

		if (child.exitCode === null) {
			try {
				child.kill();
			} catch {
				// ignore
			}

			await Promise.race([exitPromise, sleep(3000)]);
		}

		if (child.exitCode === null && process.platform === "win32") {
			try {
				spawnSync("taskkill", ["/PID", String(child.pid), "/T", "/F"], {
					stdio: "ignore",
					windowsHide: true,
				});
			} catch {
				// ignore
			}
		}

		for (let attempt = 0; attempt < 10; attempt++) {
			try {
				fs.rmSync(profileDir, { force: true, recursive: true });
				break;
			} catch {
				await sleep(100);
			}
		}
	};

	return {
		browserPath,
		close,
		exited: () => child.exitCode !== null,
		pid: child.pid ?? null,
		port,
		send: (method, params, timeoutMs) =>
			connection.send(method, params, timeoutMs),
	};
}

/**
 * Navigate the session's page to a URL and wait until the harness has defined
 * `__LAND_TEST_RUN__`.
 *
 * @param {Awaited<ReturnType<typeof launchHeadlessBrowser>>} session
 * @param {string} url
 * @param {number} timeoutMs
 */
export async function navigateHarness(session, url, timeoutMs = 15000) {
	const navigation = await session.send("Page.navigate", { url }, timeoutMs);

	if (navigation.errorText) {
		throw new Error(
			`browser navigation to ${url} failed: ${navigation.errorText}`,
		);
	}

	const deadline = Date.now() + timeoutMs;

	while (Date.now() < deadline) {
		if (session.exited()) {
			throw new Error("browser exited while loading the harness page");
		}

		try {
			const result = await session.send(
				"Runtime.evaluate",
				{
					expression:
						"document.readyState === 'complete' && typeof globalThis.__LAND_TEST_RUN__ === 'function'",
					returnByValue: true,
				},
				Math.max(1000, deadline - Date.now()),
			);

			if (result.result?.value === true) {
				return;
			}
		} catch (error) {
			// "Execution context was destroyed" during navigation is expected.
			const message =
				error instanceof Error ? error.message : String(error);

			if (
				!/context|navigat|Cannot find|detached/i.test(message) &&
				!/timed out/i.test(message)
			) {
				throw error;
			}
		}

		await sleep(25);
	}

	throw new Error(
		`timed out after ${timeoutMs}ms waiting for the harness at ${url} to define __LAND_TEST_RUN__ (is vs/land-test staged with harness.html, runner.js and vendor/mocha.js?)`,
	);
}

/**
 * Run one module in a fresh harness page and return its raw report.
 *
 * @param {Awaited<ReturnType<typeof launchHeadlessBrowser>>} session
 * @param {string} baseURL
 * @param {string} moduleID
 * @param {Record<string, unknown>} runnerOptions
 * @param {{ runTimeout?: number, loadTimeout?: number }} [options]
 * @returns {Promise<Record<string, any>>}
 */
export async function runModuleInBrowser(
	session,
	baseURL,
	moduleID,
	runnerOptions = {},
	options = {},
) {
	const runTimeout = Math.max(1000, Number(options.runTimeout) || 60000);
	const loadTimeout = Math.max(1000, Number(options.loadTimeout) || 15000);
	const nonce = `${Date.now().toString(36)}-${Math.random().toString(36).slice(2, 8)}`;
	const url = new URL("/vs/land-test/harness.html", baseURL);

	url.searchParams.set("run", nonce);

	await navigateHarness(session, url.href, loadTimeout);

	const expression = `globalThis.__LAND_TEST_RUN__(${JSON.stringify(moduleID)}, ${JSON.stringify(runnerOptions)})`;

	/** @type {any} */
	let response;

	try {
		response = await session.send(
			"Runtime.evaluate",
			{
				awaitPromise: true,
				expression,
				returnByValue: true,
				timeout: runTimeout,
				userGesture: false,
			},
			runTimeout + 5000,
		);
	} catch (error) {
		const message = error instanceof Error ? error.message : String(error);

		// Some Chromium builds reject the experimental `timeout` parameter.
		if (/timeout/i.test(message) && /param|invalid/i.test(message)) {
			response = await session.send(
				"Runtime.evaluate",
				{
					awaitPromise: true,
					expression,
					returnByValue: true,
					userGesture: false,
				},
				runTimeout + 5000,
			);
		} else {
			throw error;
		}
	}

	if (response.exceptionDetails) {
		const details = response.exceptionDetails;
		const description =
			details.exception?.description ??
			details.exception?.value ??
			details.text ??
			"unknown exception";

		throw new Error(
			`harness threw while running ${moduleID}: ${description}`,
		);
	}

	const value = response.result?.value;

	if (!value || typeof value !== "object") {
		throw new Error(
			`harness returned no report for ${moduleID} (result type ${response.result?.type ?? "unknown"})`,
		);
	}

	return value;
}
