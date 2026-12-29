/**
 * # Script/Test/lib/browser-server.mjs: staged harness files + static server
 *
 * ## Contract
 *
 * - `HARNESS_FILES`: every file the harness needs under `<out>/vs/land-test/`
 *   (flat names plus `vendor/...`). Rest's `Test::Stage::Harness` must copy
 *   these from `Element/Sky/Source/Workbench/TestHarness/`.
 * - `stageHarness(outDir, { source? })`: copies `HARNESS_FILES` from the Sky
 *   harness source into `<outDir>/land-test/` (used by the browser lane's
 *   `--stage-harness` flag and by tests; Rest does this in real builds).
 * - `missingHarnessFiles(outDir)`: lists required files absent from a staged
 *   tree.
 * - `startStaticServer({ outRoot, outDir?, repoRoot?, env? })`: loopback-only
 *   static server for a compiled out tree (`<outRoot>/vs/...`). It serves:
 *   - the staged harness and compiled modules with `Cache-Control: no-store`;
 *   - `GET /vs/land-test/env.json`: `{ product, package, fileRoot,
 *     nlsMessages? }` resolved from the out tree/repo (the harness reads it
 *     before importing product modules);
 *   - `POST /<prefix>/remoteMethod/<name>`: upstream renderer.html fixture
 *     file-operation hooks (`__readFileInTests`, `__writeFileInTests`,
 *     `__readDirInTests`, `__unlinkInTests`, `__mkdirPInTests`), restricted to
 *     the compiled out tree. A path containing `/src/vs/` (the upstream
 *     snapshot helper builds such a path from `_VSCODE_FILE_ROOT`) is mapped
 *     to `<outRoot>/vs/...` because Rest carries fixtures beside compiled
 *     tests.
 *
 * ## Limits
 *
 * - The server binds 127.0.0.1 on an ephemeral port; it is test infrastructure
 *   for the standalone browser lane, not a product server. It refuses paths
 *   that escape `outRoot`.
 * - It does not implement upstream's test-file-claim endpoints (parallel
 *   workers are out of scope; the lane runs one module per page).
 */

import fs from "node:fs";
import http from "node:http";
import path from "node:path";
import { fileURLToPath } from "node:url";

import { resolveVSCodeGlobals } from "./node-lane.mjs";

/** The Sky harness source directory. */
export const HARNESS_SOURCE = path.resolve(
	fileURLToPath(new URL("../../..", import.meta.url)),
	"Element",
	"Sky",
	"Source",
	"Workbench",
	"TestHarness",
);

/** Every file the browser harness needs under `<out>/vs/land-test/`. */
export const HARNESS_FILES = Object.freeze([
	"harness.html",
	"runner.js",
	"bridge.js",
	"assert.js",
	"vendor/mocha.js",
	"vendor/mocha.css",
	"vendor/sinon-esm.js",
	"vendor/sinon-test-es.js",
	"vendor/xterm.mjs",
	"vendor/iconv-lite-umd.js",
	"vendor/jschardet.min.js",
]);

const MIME_TYPES = new Map([
	[".css", "text/css; charset=utf-8"],
	[".html", "text/html; charset=utf-8"],
	[".js", "text/javascript; charset=utf-8"],
	[".json", "application/json; charset=utf-8"],
	[".map", "application/json; charset=utf-8"],
	[".mjs", "text/javascript; charset=utf-8"],
	[".png", "image/png"],
	[".svg", "image/svg+xml"],
	[".ttf", "font/ttf"],
	[".txt", "text/plain; charset=utf-8"],
	[".woff", "font/woff"],
	[".woff2", "font/woff2"],
]);

/**
 * Copy the harness files from the Sky source into `<outDir>/land-test/`.
 *
 * @param {string} outDir the compiled `vs` directory
 * @param {{ source?: string }} [options]
 * @returns {string[]} copied relative paths
 */
export function stageHarness(outDir, options = {}) {
	const source = options.source ?? HARNESS_SOURCE;

	if (!fs.existsSync(source)) {
		throw new Error(
			`harness source directory not found: ${source} (set --harness <dir> or LandTestHarness)`,
		);
	}

	const target = path.join(outDir, "land-test");
	const copied = [];

	for (const relative of HARNESS_FILES) {
		const from = path.join(source, ...relative.split("/"));
		const to = path.join(target, ...relative.split("/"));

		if (!fs.existsSync(from)) {
			throw new Error(
				`harness asset missing in source: ${from} (run pnpm install so the browser test devDependencies exist, or restore the vendored file)`,
			);
		}

		// Write-if-changed: repeated `--stage` runs (and concurrent lanes
		// sharing one staged tree) skip byte-identical harness assets instead
		// of recopying vendor bundles such as Mocha/Sinon on every run.
		let unchanged = false;

		try {
			const destination = fs.statSync(to);
			const origin = fs.statSync(from);

			unchanged =
				destination.isFile() &&
				origin.isFile() &&
				destination.size === origin.size &&
				fs.readFileSync(to).equals(fs.readFileSync(from));
		} catch {
			unchanged = false;
		}

		if (!unchanged) {
			fs.mkdirSync(path.dirname(to), { recursive: true });
			fs.copyFileSync(from, to);
		}

		copied.push(relative);
	}

	return copied;
}

/**
 * List required harness files missing from `<outDir>/land-test/`.
 *
 * @param {string} outDir
 * @returns {string[]}
 */
export function missingHarnessFiles(outDir) {
	const target = path.join(outDir, "land-test");

	return HARNESS_FILES.filter(
		(relative) => !fs.existsSync(path.join(target, ...relative.split("/"))),
	);
}

/**
 * @param {string} candidate
 * @param {string} root
 * @returns {boolean}
 */
function isInside(root, candidate) {
	const relative = path.relative(root, candidate);

	return (
		relative === "" ||
		(!relative.startsWith("..") && !path.isAbsolute(relative))
	);
}

/**
 * Map a fixture RPC path onto a file under the compiled out tree.
 *
 * @param {unknown} rawPath
 * @param {string} outRoot
 * @returns {string}
 */
export function resolveFixturePath(rawPath, outRoot) {
	let text = String(rawPath ?? "").replace(/\\/g, "/");
	const root = path.resolve(outRoot);

	if (text.length === 0) {
		throw new Error("fixture path is empty");
	}

	// Upstream's snapshot helper builds `<fileRoot>/../src/vs/...`; Rest
	// carries fixture files beside the compiled modules, under `<out>/vs/...`.
	const srcIndex = text.indexOf("/src/vs/");

	if (srcIndex >= 0) {
		text = text.slice(srcIndex + "/src/".length);
	} else if (text.startsWith("src/vs/")) {
		text = text.slice("src/".length);
	} else if (text.startsWith("/") || /^[A-Za-z]:\//.test(text)) {
		const absolute = path.resolve(text);

		if (isInside(root, absolute)) {
			return absolute;
		}

		const vsIndex = text.lastIndexOf("/vs/");

		if (vsIndex >= 0) {
			text = text.slice(vsIndex + 1);
		} else {
			text = text.replace(/^\/+/, "");
		}
	}

	const resolved = path.resolve(root, text);

	if (!isInside(root, resolved)) {
		throw new Error(
			`fixture path escapes the compiled out tree: ${rawPath}`,
		);
	}

	return resolved;
}

/**
 * Execute one upstream fixture file-operation hook.
 *
 * @param {string} method
 * @param {unknown[]} args
 * @param {string} outRoot
 * @returns {Promise<unknown>}
 */
export async function runFixtureMethod(method, args, outRoot) {
	const [rawPath, ...rest] = args;
	const file = () => resolveFixturePath(rawPath, outRoot);

	switch (method) {
		case "__readFileInTests":
			return fs.promises.readFile(file(), "utf8");
		case "__writeFileInTests":
			await fs.promises.writeFile(file(), String(rest[0] ?? ""), "utf8");

			return null;
		case "__readDirInTests":
			return fs.promises.readdir(file());
		case "__unlinkInTests":
			await fs.promises.unlink(file());

			return null;
		case "__mkdirPInTests":
			await fs.promises.mkdir(file(), { recursive: true });

			return null;
		default:
			throw new Error(`unknown fixture RPC method: ${method}`);
	}
}

/**
 * @param {http.IncomingMessage} request
 * @returns {Promise<any[]>}
 */
function readJSONBody(request) {
	return new Promise((resolve, reject) => {
		const chunks = [];
		let size = 0;

		request.on("data", (chunk) => {
			size += chunk.length;

			if (size > 16 * 1024 * 1024) {
				reject(new Error("fixture RPC body too large"));
				request.destroy();
				return;
			}

			chunks.push(chunk);
		});
		request.on("end", () => {
			try {
				const text = Buffer.concat(chunks).toString("utf8");

				if (text.trim().length === 0) {
					resolve([]);
					return;
				}

				const parsed = JSON.parse(text);

				resolve(Array.isArray(parsed) ? parsed : [parsed]);
			} catch (error) {
				reject(error);
			}
		});
		request.on("error", reject);
	});
}

/**
 * Start the loopback static server for a compiled out tree.
 *
 * @param {{
 *   outRoot: string,
 *   outDir?: string,
 *   repoRoot?: string,
 *   env?: { product?: any, package?: any, nlsMessages?: any } | null,
 * }} options
 * @returns {Promise<{ url: string, port: number, outRoot: string, close: () => Promise<void> }>}
 */
export async function startStaticServer(options) {
	const outRoot = path.resolve(options.outRoot);
	const outDir = path.resolve(options.outDir ?? path.join(outRoot, "vs"));
	const repoRoot = options.repoRoot ?? process.cwd();
	const explicitEnv = options.env ?? null;

	/** @type {{ product: any, package: any, nlsMessages?: any } | null} */
	let resolvedEnv = null;

	if (!explicitEnv) {
		try {
			const globals = resolveVSCodeGlobals(repoRoot, outDir, outRoot);

			resolvedEnv = {
				package: globals.packageJSON,
				product: globals.productJSON,
			};

			if (globals.nlsMessages !== undefined) {
				resolvedEnv.nlsMessages = globals.nlsMessages;
			}
		} catch {
			resolvedEnv = { package: {}, product: {} };
		}
	}

	let baseURL = "";

	const send = (
		response,
		status,
		body,
		type = "text/plain; charset=utf-8",
	) => {
		response.writeHead(status, {
			"Cache-Control": "no-store",
			"Content-Type": type,
		});
		response.end(body);
	};

	const server = http.createServer(async (request, response) => {
		try {
			const url = new URL(request.url ?? "/", "http://127.0.0.1");
			const pathname = url.pathname;

			// Fixture file-operation RPC (upstream renderer.html convention).
			const rpc = /^\/([^/]+)\/remoteMethod\/([A-Za-z0-9_]+)$/.exec(
				pathname,
			);

			if (rpc) {
				if (request.method !== "POST") {
					send(response, 405, "method not allowed");
					return;
				}

				const method = rpc[2];

				try {
					const args = await readJSONBody(request);
					const result = await runFixtureMethod(
						method,
						args,
						outRoot,
					);

					send(
						response,
						200,
						JSON.stringify(result ?? null),
						"application/json; charset=utf-8",
					);
				} catch (error) {
					send(
						response,
						500,
						error instanceof Error ? error.message : String(error),
					);
				}

				return;
			}

			if (request.method !== "GET" && request.method !== "HEAD") {
				send(response, 405, "method not allowed");
				return;
			}

			if (pathname === "/vs/land-test/env.json") {
				const env = explicitEnv ??
					resolvedEnv ?? {
						package: {},
						product: {},
					};
				const payload = {
					...env,
					fileRoot: new URL("/", baseURL).href,
				};

				send(
					response,
					200,
					JSON.stringify(payload),
					"application/json; charset=utf-8",
				);
				return;
			}

			let relative;

			try {
				relative = decodeURIComponent(pathname).replace(/^\/+/, "");
			} catch {
				send(response, 400, "bad path");
				return;
			}

			const file = path.resolve(outRoot, relative);

			if (!isInside(outRoot, file)) {
				send(response, 403, "forbidden");
				return;
			}

			let stat;

			try {
				stat = await fs.promises.stat(file);
			} catch {
				send(response, 404, `not found: ${pathname}`);
				return;
			}

			if (!stat.isFile()) {
				send(response, 404, `not found: ${pathname}`);
				return;
			}

			const type =
				MIME_TYPES.get(path.extname(file).toLowerCase()) ??
				"application/octet-stream";

			response.writeHead(200, {
				"Cache-Control": "no-store",
				"Content-Length": stat.size,
				"Content-Type": type,
			});

			if (request.method === "HEAD") {
				response.end();
				return;
			}

			fs.createReadStream(file)
				.on("error", () => {
					response.destroy();
				})
				.pipe(response);
		} catch (error) {
			if (!response.headersSent) {
				send(
					response,
					500,
					error instanceof Error
						? error.stack || error.message
						: String(error),
				);
			} else {
				response.destroy();
			}
		}
	});

	await new Promise((resolve, reject) => {
		server.once("error", reject);
		server.listen(0, "127.0.0.1", () => resolve(undefined));
	});

	const address = server.address();
	const port = typeof address === "object" && address ? address.port : 0;

	baseURL = `http://127.0.0.1:${port}`;

	return {
		close: () =>
			new Promise((resolve) => {
				server.close(() => resolve());
				server.closeAllConnections?.();
				server.closeIdleConnections?.();
			}),
		outRoot,
		port,
		url: baseURL,
	};
}
