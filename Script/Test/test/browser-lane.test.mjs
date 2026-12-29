import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import fs from "node:fs";
import net from "node:net";
import path from "node:path";
import { test } from "node:test";
import { fileURLToPath } from "node:url";

import {
	adaptBrowserModuleReport,
	runBrowserLane,
	validateGrep,
} from "../lanes/browser.mjs";
import { findBrowser, launchHeadlessBrowser } from "../lib/browser-cdp.mjs";
import {
	browserEligibility,
	browserRequirementAssets,
} from "../lib/browser-eligibility.mjs";
import {
	evalInWebView,
	loadBridge,
	parseReplReply,
	ReplClient,
	runModuleViaRepl,
} from "../lib/browser-repl.mjs";
import {
	HARNESS_FILES,
	missingHarnessFiles,
	resolveFixturePath,
	runFixtureMethod,
	stageHarness,
	startStaticServer,
} from "../lib/browser-server.mjs";
import { makeFixture, REPO_ROOT } from "./helpers/fixture.mjs";

const LANE_CLI = path.join(REPO_ROOT, "Script", "Test", "lanes", "browser.mjs");
const browserPath = findBrowser();

function mod(moduleID, layer = "common", extra = {}) {
	return { kind: "test", layer, module: moduleID, ...extra };
}

function host(browser, extra = {}) {
	return {
		browser,
		electron: true,
		electronOnly: false,
		node: false,
		...extra,
	};
}

function runLaneCLI(fixture, args, options = {}) {
	const result = spawnSync(process.execPath, [LANE_CLI, ...args], {
		cwd: options.cwd ?? REPO_ROOT,
		encoding: "utf8",
		env: { ...process.env, ...(options.env ?? {}) },
		timeout: 180_000,
	});

	let report = null;

	if (fs.existsSync(fixture.reportPath)) {
		try {
			report = JSON.parse(fs.readFileSync(fixture.reportPath, "utf8"));
		} catch {
			report = null;
		}
	}

	return {
		report,
		signal: result.signal,
		status: result.status,
		stderr: result.stderr,
		stdout: result.stdout,
	};
}

function byModule(report) {
	return new Map(report.modules.map((entry) => [entry.module, entry]));
}

// ---- pure eligibility / adaptation -----------------------------------------

test("browser eligibility: schema-2 host flags win; requirements and layers exclude", () => {
	assert.deepEqual(
		browserEligibility(
			mod("vs/base/test/common/a.test", "common", {
				hosts: ["browser", "node", "electron"],
			}),
			{ host: { browser: true, node: true }, requirements: {} },
		),
		{ applicable: true },
	);
	const excluded = browserEligibility(
		mod("vs/base/test/common/a.test", "common", {
			hosts: ["node", "electron"],
		}),
		{
			host: { browser: false, node: true },
			requirements: { nodeBuiltin: true },
		},
	);
	assert.equal(excluded.applicable, false);
	assert.match(excluded.reason, /Node builtin/);

	const electron = browserEligibility(
		mod("vs/base/test/common/b.test", "common", { hosts: ["browser"] }),
		{ requirements: { electron: true } },
	);
	assert.equal(electron.applicable, false);
	assert.match(electron.reason, /Electron/);

	const emptyHosts = browserEligibility(
		mod("vs/base/test/common/c.test", "common", { hosts: [] }),
		{ requirements: {} },
	);
	assert.equal(emptyHosts.applicable, false);
	assert.match(emptyHosts.reason, /lists no hosts/);

	// schema-1 fallback (no explicit hosts): layer and path rules.
	for (const [id, layer, expected] of [
		["vs/base/test/browser/dom.test", "browser", true],
		["vs/base/test/common/strings.test", "common", true],
		["vs/base/test/node/path.test", "node", false],
		["vs/workbench/test/electron-browser/x.test", "electron", false],
		["vs/sessions/test/web.test", "unknown", true],
		["vs/foo/test/common/node/helper.test", "common", false],
	]) {
		const decision = browserEligibility(
			{ hosts: null, kind: "test", layer, module: id },
			null,
		);
		assert.equal(
			decision.applicable,
			expected,
			`${id}: ${decision.reason ?? "eligible"}`,
		);
	}

	const notTest = browserEligibility(
		mod("vs/base/test/common/helper.test", "common", {
			hosts: ["browser"],
			kind: "helper",
		}),
		null,
	);
	assert.equal(notTest.applicable, false);
	assert.match(notTest.reason, /not a runnable test module/);
});

test("browser requirement assets: sinon and sinon-test map to vendored bundles", () => {
	assert.deepEqual(
		browserRequirementAssets({
			requirements: { css: true, sinon: true, sinonTest: true },
		}),
		[
			{ asset: "sinon-esm.js", packageName: "sinon" },
			{ asset: "sinon-test-es.js", packageName: "sinon-test" },
		],
	);
	assert.deepEqual(browserRequirementAssets(null), []);
	assert.deepEqual(
		browserRequirementAssets({ requirements: { css: true } }),
		[],
	);
});

test("adaptBrowserModuleReport maps host states and empty/filtered modules", () => {
	const passed = adaptBrowserModuleReport(
		{
			duration_ms: 12,
			error: null,
			failed: 0,
			failures: [],
			filtered: 0,
			host: "workbench-iframe",
			layer: "common",
			module: "vs/base/test/common/a.test",
			passed: 2,
			pending: 1,
			schema: 1,
			state: "passed",
			tests: [{ durationMs: 1, state: "passed", title: "a" }],
		},
		{ layer: "common", module: "vs/base/test/common/a.test" },
		{ grep: null },
	);
	assert.equal(passed.state, "passed");
	assert.equal(passed.passed, 2);
	assert.equal(passed.pending, 1);
	assert.equal(passed.durationMs, 12);
	assert.deepEqual(passed.tests, [
		{ durationMs: 1, state: "passed", title: "a" },
	]);

	const empty = adaptBrowserModuleReport(
		{
			failed: 0,
			failures: [],
			module: "vs/base/test/common/e.test",
			passed: 0,
			pending: 0,
			state: "passed",
		},
		{ layer: "common", module: "vs/base/test/common/e.test" },
		{ grep: null },
	);
	assert.equal(empty.state, "empty");
	assert.equal(empty.failures[0].type, "empty");

	const filtered = adaptBrowserModuleReport(
		{
			failed: 0,
			failures: [],
			module: "vs/base/test/common/f.test",
			passed: 0,
			pending: 0,
			state: "passed",
		},
		{ layer: "common", module: "vs/base/test/common/f.test" },
		{ grep: "nomatch" },
	);
	assert.equal(filtered.state, "filtered");
	assert.match(filtered.reason, /grep matched no tests/);

	const errored = adaptBrowserModuleReport(
		{
			error: "load boom",
			failures: [],
			module: "vs/base/test/common/x.test",
			state: "errored",
		},
		{ layer: "common", module: "vs/base/test/common/x.test" },
	);
	assert.equal(errored.state, "error");
	assert.equal(errored.failures[0].type, "load");

	const hook = adaptBrowserModuleReport(
		{
			failed: 1,
			failures: [
				{
					full_title: 'suite "before all" hook',
					message: "setup boom",
					stack: "Error: setup boom",
					suite: "suite",
					title: '"before all" hook',
					type: "hook",
				},
			],
			module: "vs/base/test/common/h.test",
			passed: 0,
			state: "failed",
		},
		{ layer: "common", module: "vs/base/test/common/h.test" },
	);
	assert.equal(hook.state, "failed");
	assert.equal(hook.failures[0].type, "hook");
});

test("validateGrep accepts plain/regex and rejects malformed regex", () => {
	assert.equal(validateGrep(null), null);
	assert.equal(validateGrep(""), null);
	assert.equal(validateGrep("foo bar"), "foo bar");
	assert.equal(validateGrep("/foo/i"), "/foo/i");
	assert.throws(() => validateGrep("/[/"), /invalid --grep/);
});

test("legacy no-out call returns synchronous exit 3 report (old run.mjs shape)", () => {
	const result = runBrowserLane({
		grep: null,
		modules: ["vs/base/test/common/a.test"],
		variant: "Full",
	});
	assert.equal(typeof result.then, "undefined");
	assert.equal(result.exitCode, 3);
	assert.equal(result.report.lane, "browser");
	assert.equal(result.report.ok, false);
	assert.match(result.report.errors.join("\n"), /not wired/);
});

test("runBrowserLane with out and invalid grep returns usage error exit 2", async () => {
	const fixture = makeFixture({ modules: [] });
	try {
		const result = await runBrowserLane({
			grep: "/[/",
			out: fixture.vsDir,
			repoRoot: REPO_ROOT,
		});
		assert.equal(result.exitCode, 2);
		assert.match(result.report.errors.join("\n"), /invalid --grep/);
	} finally {
		fixture.cleanup();
	}
});

// ---- fixture RPC + static server -------------------------------------------

test("fixture RPC paths map upstream snapshot paths into the compiled out tree", async () => {
	const fixture = makeFixture({ modules: [] });
	try {
		const mapped = resolveFixturePath(
			"C:\\Land\\out\\src\\vs\\base\\test\\common\\__snapshots__\\a.snap",
			fixture.root,
		);
		assert.equal(
			mapped,
			path.join(
				fixture.root,
				"vs",
				"base",
				"test",
				"common",
				"__snapshots__",
				"a.snap",
			),
		);
		assert.throws(
			() => resolveFixturePath("../../outside.txt", fixture.root),
			/escapes the compiled out tree/,
		);

		const dir = path.join(
			fixture.vsDir,
			"base/test/common/__fixtures_tmp__",
		);
		await runFixtureMethod("__mkdirPInTests", [dir], fixture.root);
		await runFixtureMethod(
			"__writeFileInTests",
			[dir + "/data.txt", "hello"],
			fixture.root,
		);
		assert.equal(
			await runFixtureMethod(
				"__readFileInTests",
				[dir + "/data.txt"],
				fixture.root,
			),
			"hello",
		);
		assert.deepEqual(
			await runFixtureMethod("__readDirInTests", [dir], fixture.root),
			["data.txt"],
		);
		await runFixtureMethod(
			"__unlinkInTests",
			[dir + "/data.txt"],
			fixture.root,
		);
		assert.deepEqual(
			await runFixtureMethod("__readDirInTests", [dir], fixture.root),
			[],
		);
	} finally {
		fixture.cleanup();
	}
});

test("static server serves out tree, env.json and fixture RPC over loopback", async () => {
	const fixture = makeFixture({ modules: [] });
	fs.writeFileSync(
		path.join(fixture.root, "product.json"),
		JSON.stringify({ nameShort: "Land Static Fixture" }),
	);
	fs.mkdirSync(path.join(fixture.vsDir, "land-test"), { recursive: true });
	fs.writeFileSync(
		path.join(fixture.vsDir, "land-test", "harness.html"),
		"<!doctype html>ok",
	);
	fs.writeFileSync(
		path.join(fixture.vsDir, "base-fixture.js"),
		"export const value = 7;\n",
	);

	let server;

	try {
		server = await startStaticServer({
			outDir: fixture.vsDir,
			outRoot: fixture.root,
			repoRoot: REPO_ROOT,
		});
		assert.match(server.url, /^http:\/\/127\.0\.0\.1:\d+$/);

		const page = await fetch(`${server.url}/vs/land-test/harness.html`);
		assert.equal(page.status, 200);
		assert.match(page.headers.get("content-type"), /text\/html/);
		assert.equal(await page.text(), "<!doctype html>ok");

		const module = await fetch(`${server.url}/vs/base-fixture.js`);
		assert.equal(module.status, 200);
		assert.match(module.headers.get("content-type"), /javascript/);
		assert.match(await module.text(), /value = 7/);

		const env = await (
			await fetch(`${server.url}/vs/land-test/env.json`)
		).json();
		assert.equal(env.product.nameShort, "Land Static Fixture");
		assert.equal(env.package.name, "land-test-fixture");
		assert.equal(env.fileRoot, `${server.url}/`);

		const missing = await fetch(`${server.url}/vs/nope.js`);
		assert.equal(missing.status, 404);

		const write = await fetch(
			`${server.url}/vs/remoteMethod/__writeFileInTests`,
			{
				body: JSON.stringify(["vs/rpc-fixture.txt", "written by rpc"]),
				headers: { "Content-Type": "application/json" },
				method: "POST",
			},
		);
		assert.equal(write.status, 200);
		assert.equal(await write.json(), null);
		assert.equal(
			fs.readFileSync(
				path.join(fixture.vsDir, "rpc-fixture.txt"),
				"utf8",
			),
			"written by rpc",
		);

		const read = await fetch(
			`${server.url}/vs/remoteMethod/__readFileInTests`,
			{
				body: JSON.stringify(["vs/rpc-fixture.txt"]),
				headers: { "Content-Type": "application/json" },
				method: "POST",
			},
		);
		assert.equal(await read.json(), "written by rpc");

		const escape = await fetch(
			`${server.url}/vs/remoteMethod/__readFileInTests`,
			{
				body: JSON.stringify(["../../outside.txt"]),
				headers: { "Content-Type": "application/json" },
				method: "POST",
			},
		);
		assert.equal(escape.status, 500);
		assert.match(await escape.text(), /escapes the compiled out tree/);
	} finally {
		await server?.close();
		fixture.cleanup();
	}
});

// ---- DebugREPL client (fake loopback server, no Tauri) ---------------------

test("DebugREPL client speaks the line protocol and decodes eval values", async () => {
	const requests = [];
	const server = net.createServer((socket) => {
		let buffer = "";
		socket.setEncoding("utf8");
		socket.on("data", (chunk) => {
			buffer += chunk;
			let newline;
			while ((newline = buffer.indexOf("\n")) >= 0) {
				const line = buffer.slice(0, newline);
				buffer = buffer.slice(newline + 1);
				requests.push(line);
				let request;
				try {
					request = JSON.parse(line);
				} catch {
					socket.write('err {"kind":"usage"}\n');
					continue;
				}
				if (
					request.form === "eval" &&
					/typeof m\.run/.test(request.js)
				) {
					socket.write(
						`ok ${JSON.stringify({ id: 1, undefined: false, value: "function" })}\n`,
					);
				} else if (
					request.form === "eval" &&
					/__LAND_TEST__\.run/.test(request.js)
				) {
					socket.write(
						`ok ${JSON.stringify({
							id: 2,
							undefined: false,
							value: {
								failed: 0,
								module: "vs/base/test/common/a.test",
								passed: 1,
								state: "passed",
							},
						})}\n`,
					);
				} else {
					socket.write('err {"kind":"eval_error","id":1}\n');
				}
			}
		});
	});

	await new Promise((resolve) => server.listen(0, "127.0.0.1", resolve));
	const port = server.address().port;
	let client;

	try {
		client = await ReplClient.connect({ port, timeoutMs: 2000 });
		await loadBridge(client, "/Static/Application/vs/land-test/bridge.js");
		const report = await runModuleViaRepl(
			client,
			"vs/base/test/common/a.test",
			{ case_timeout_ms: 1000, include_tests: false, timeout_ms: 5000 },
			{ runTimeout: 5000 },
		);
		assert.equal(report.state, "passed");
		assert.equal(report.passed, 1);
		assert.equal(requests.length, 2);
		assert.match(requests[0], /"form":"eval"/);
		assert.match(requests[0], /typeof m\.run/);
		assert.match(requests[1], /__LAND_TEST__\.run/);

		const value = await evalInWebView(client, "1 + 1", 1000).catch(
			() => null,
		);
		assert.equal(value, null); // fake server answered err for unknown js

		assert.deepEqual(
			parseReplReply('ok {"id":1,"value":42,"undefined":false}'),
			{
				ok: true,
				payload: { id: 1, undefined: false, value: 42 },
				value: 42,
			},
		);
		assert.equal(parseReplReply('err {"kind":"timeout"}').ok, false);
	} finally {
		client?.close();
		await new Promise((resolve) => server.close(resolve));
	}
});

test("DebugREPL client reports a clear error when nothing is listening", async () => {
	const probe = net.createServer();
	await new Promise((resolve) => probe.listen(0, "127.0.0.1", resolve));
	const port = probe.address().port;
	await new Promise((resolve) => probe.close(resolve));
	await assert.rejects(
		() => ReplClient.connect({ port, timeoutMs: 1000 }),
		/cannot connect to DebugREPL/,
	);
});

// ---- real headless browser end-to-end --------------------------------------

const browserFixtureModules = [
	mod("vs/base/test/common/pass.test", "common", {
		host: host(true, { node: true }),
	}),
	mod("vs/base/test/browser/domish.test", "browser", { host: host(true) }),
	mod("vs/base/test/common/sinon.test", "common", {
		host: host(true),
		requirements: { sinon: true, sinonTest: true },
	}),
	mod("vs/base/test/common/env.test", "common", {
		host: host(true, { node: true }),
	}),
	mod("vs/base/test/common/css.test", "common", {
		host: host(true),
		requirements: { css: true },
	}),
	mod("vs/base/test/common/rpc.test", "common", {
		host: host(true),
		requirements: { fileAccess: true, fixture: true },
	}),
	mod("vs/base/test/common/uncaught.test", "common", { host: host(true) }),
	mod("vs/base/test/common/fail.test", "common", {
		host: host(true, { node: true }),
	}),
	mod("vs/base/test/common/empty.test", "common", {
		host: host(true, { node: true }),
	}),
	mod("vs/base/test/node/nodeonly.test", "node", {
		host: host(false, { node: true }),
		requirements: { nodeBuiltin: true },
	}),
	mod("vs/base/test/electron-browser/electrononly.test", "electron", {
		host: host(false, { electronOnly: true }),
		requirements: { electron: true },
	}),
];

const browserFixtureFiles = {
	"vs/base/test/browser/domish.test": `
import assert from 'assert';
suite('browser dom', () => {
	test('has a document and product safety overrides', () => {
		assert.strictEqual(typeof document, 'object');
		assert.throws(() => window.alert('x'), /not supported in tests/);
		assert.throws(() => window.confirm('x'), /not supported in tests/);
		assert.throws(() => window.open('x'), /not supported in tests/);
	});
	test('upstream renderer timing hook is installed', () => {
		assert.strictEqual(typeof Mocha.Runner.immediately, 'function');
	});
	test('upstream CSS loader hooks exist', () => {
		assert.strictEqual(typeof globalThis._VSCODE_CSS_LOAD, 'function');
		assert.strictEqual(typeof globalThis._LOAD_CSS_WORKER, 'function');
	});
});
`,
	"vs/base/test/common/css.test": `
import assert from 'assert';
globalThis._LOAD_CSS_WORKER?.(new URL('./fixture.css', import.meta.url).pathname);
suite('css', () => {
	test('rewritten css loader loaded the stylesheet', () => {
		const el = document.createElement('div');
		el.className = 'land-fixture-css';
		document.body.appendChild(el);
		assert.strictEqual(getComputedStyle(el).color, 'rgb(1, 2, 3)');
		el.remove();
	});
});
`,
	"vs/base/test/common/empty.test": `
// registers no tests
export const nothing = 1;
`,
	"vs/base/test/common/env.test": `
import assert from 'assert';
suite('host env', () => {
	test('product and package JSON are applied before import', () => {
		assert.strictEqual(globalThis._VSCODE_PACKAGE_JSON.name, 'land-test-fixture');
		assert.strictEqual(globalThis._VSCODE_PACKAGE_JSON.version, '1.0.0');
		assert.strictEqual(globalThis._VSCODE_PRODUCT_JSON.nameShort, 'Land Browser Fixture');
	});
});
`,
	"vs/base/test/common/fail.test": `
import assert from 'assert';
suite('failing suite', () => {
	test('passes', () => {});
	test('fails with assertion', () => { assert.strictEqual(1, 2, 'one is not two'); });
	test('async rejects', async () => { throw new Error('async boom'); });
});
`,
	"vs/base/test/common/pass.test": `
import assert from 'assert';
suite('real mocha', () => {
	let value = 0;
	setup(() => { value = 1; });
	teardown(() => { if (value === 99) throw new Error('bad teardown'); });
	test('sync passes', () => { assert.strictEqual(value, 1); });
	test('async passes', async () => { await Promise.resolve(); assert.strictEqual(value, 1); });
	test('done passes', (done) => { setTimeout(() => done(), 1); });
	suite('nested', () => {
		setup(() => { value += 1; });
		test('sees parent setup', () => { assert.strictEqual(value, 2); });
	});
	test.skip('skipped', () => { throw new Error('must not run'); });
	test('this.skip', function () { this.skip(); });
	test('this.timeout accepted', async function () { this.timeout(1000); await Promise.resolve(); });
});
`,
	"vs/base/test/common/rpc.test": `
import assert from 'assert';
suite('fixture rpc', () => {
	test('reads, writes, lists and removes files under out root', async () => {
		const dir = 'vs/base/test/common/__fixtures_tmp__';
		await __mkdirPInTests(dir);
		await __writeFileInTests(dir + '/data.txt', 'hello fixture');
		assert.strictEqual(await __readFileInTests(dir + '/data.txt'), 'hello fixture');
		const entries = await __readDirInTests(dir);
		assert.ok(entries.includes('data.txt'));
		await __unlinkInTests(dir + '/data.txt');
	});
});
`,
	"vs/base/test/common/sinon.test": `
import assert from 'assert';
import * as sinon from 'sinon';
import sinonTest from 'sinon-test';
const sinonTestFn = sinonTest(sinon);
suite('sinon', () => {
	test('stub works via upstream import shape', sinonTestFn(function () {
		const obj = { value: () => 1 };
		const stub = this.stub(obj, 'value').returns(42);
		assert.strictEqual(obj.value(), 42);
		assert.ok(stub.calledOnce);
	}));
	test('sinon-test fake timer clock advances global timers', sinonTestFn(function () {
		const clock = this.clock;
		let fired = false;
		setTimeout(() => { fired = true; }, 100);
		clock.tick(100);
		assert.strictEqual(fired, true);
	}));
});
`,
	"vs/base/test/common/uncaught.test": `
import assert from 'assert';
suite('uncaught attribution', () => {
	test('async throw fails the module with its message', async () => {
		setTimeout(() => { throw new Error('late uncaught boom'); }, 0);
		await new Promise(resolve => setTimeout(resolve, 40));
		assert.ok(true);
	});
});
`,
	"vs/base/test/electron-browser/electrononly.test": `
throw new Error('electron-only module must never be imported in browser lane');
`,
	"vs/base/test/node/nodeonly.test": `
throw new Error('node-only module must never be imported in browser lane');
`,
};

function makeBrowserFixture(options = {}) {
	const fixture = makeFixture({
		files: browserFixtureFiles,
		modules: options.modules ?? browserFixtureModules,
		schema: 2,
	});
	fs.mkdirSync(path.join(fixture.vsDir, "base/test/common"), {
		recursive: true,
	});
	fs.writeFileSync(
		path.join(fixture.vsDir, "base/test/common/fixture.css"),
		".land-fixture-css { color: rgb(1, 2, 3); }\n",
	);
	fs.writeFileSync(
		path.join(fixture.root, "product.json"),
		JSON.stringify({ nameShort: "Land Browser Fixture" }),
	);
	stageHarness(fixture.vsDir);
	return fixture;
}

test(
	"standalone browser lane runs real Mocha in headless Chromium and emits the shared report",
	{
		skip:
			!browserPath &&
			"no installed Chromium-family browser (Edge/Chrome/Chromium/Brave)",
	},
	(t) => {
		const fixture = makeBrowserFixture();
		t.after(() => fixture.cleanup());

		const result = runLaneCLI(fixture, [
			"--mode",
			"standalone",
			"--out",
			fixture.vsDir,
			"--json",
			fixture.reportPath,
			"--variant",
			"Full",
			"--timeout",
			"3000",
			"--include-tests",
		]);

		assert.equal(result.signal, null, result.stderr);
		assert.equal(result.status, 1, `${result.stdout}\n${result.stderr}`);
		assert.ok(result.report, result.stderr);

		const report = result.report;
		assert.equal(report.schema, "land.test.report.v1");
		assert.equal(report.lane, "browser");
		assert.equal(report.variant, "Full");
		assert.deepEqual(report.package, {
			name: "land-test-fixture",
			version: "1.0.0",
		});
		assert.equal(report.manifest.schema, 2);
		assert.equal(report.manifest.moduleCount, browserFixtureModules.length);
		assert.equal(report.ok, false);
		assert.deepEqual(report.errors, []);

		const modules = byModule(report);
		const pass = modules.get("vs/base/test/common/pass.test");
		assert.equal(pass.state, "passed");
		assert.equal(pass.passed, 5);
		assert.equal(pass.pending, 2);
		assert.equal(pass.failed, 0);
		assert.equal(pass.tests.length, 7);

		assert.equal(
			modules.get("vs/base/test/browser/domish.test").state,
			"passed",
		);
		assert.equal(modules.get("vs/base/test/common/domish.test"), undefined);

		const sinonEntry = modules.get("vs/base/test/common/sinon.test");
		assert.equal(
			sinonEntry.state,
			"passed",
			JSON.stringify(sinonEntry.failures),
		);
		assert.equal(sinonEntry.passed, 2);

		assert.equal(
			modules.get("vs/base/test/common/env.test").state,
			"passed",
		);
		assert.equal(
			modules.get("vs/base/test/common/css.test").state,
			"passed",
		);
		assert.equal(
			modules.get("vs/base/test/common/rpc.test").state,
			"passed",
		);

		const uncaught = modules.get("vs/base/test/common/uncaught.test");
		assert.equal(uncaught.state, "failed");
		assert.equal(uncaught.failed, 1);
		assert.match(
			uncaught.failures.map((failure) => failure.message).join("\n"),
			/late uncaught boom/,
		);

		const failing = modules.get("vs/base/test/common/fail.test");
		assert.equal(failing.state, "failed");
		assert.equal(failing.passed, 1);
		assert.equal(failing.failed, 2);
		assert.match(
			failing.failures.map((failure) => failure.message).join("\n"),
			/one is not two/,
		);

		const empty = modules.get("vs/base/test/common/empty.test");
		assert.equal(empty.state, "empty");
		assert.equal(empty.failures[0].type, "empty");

		// Browser-inapplicable modules are never imported (their sources throw).
		for (const id of [
			"vs/base/test/node/nodeonly.test",
			"vs/base/test/electron-browser/electrononly.test",
		]) {
			const entry = modules.get(id);
			assert.equal(entry.state, "not_applicable");
			assert.ok(entry.reason.length > 0);
			assert.equal(entry.failed, 0);
		}

		assert.equal(report.totals.notApplicable, 2);
		assert.equal(report.totals.emptyModules, 1);
		assert.equal(report.totals.failedModules, 2);
	},
);

test(
	"run.mjs --lane browser forwards out/module/grep/timeout to the real lane",
	{ skip: !browserPath && "no installed Chromium-family browser" },
	(t) => {
		const fixture = makeBrowserFixture();
		t.after(() => fixture.cleanup());

		const result = spawnSync(
			process.execPath,
			[
				path.join(REPO_ROOT, "Script", "Test", "run.mjs"),
				"--lane",
				"browser",
				"--out",
				fixture.vsDir,
				"--module",
				"vs/base/test/common/pass.test",
				"--grep",
				"/SYNC PASSES|this\\.skip/i",
				"--timeout",
				"2000",
				"--json",
				fixture.reportPath,
				"--variant",
				"Full",
				"--reporter",
				"none",
			],
			{ cwd: REPO_ROOT, encoding: "utf8", timeout: 180_000 },
		);
		const report = JSON.parse(fs.readFileSync(fixture.reportPath, "utf8"));

		assert.equal(
			result.status,
			0,
			`${result.stdout}\n${result.stderr}\n${JSON.stringify(report.errors)}`,
		);
		assert.equal(report.lane, "browser");
		assert.equal(report.ok, true);
		assert.equal(report.modules.length, 1);
		const pass = report.modules[0];
		assert.equal(pass.module, "vs/base/test/common/pass.test");
		assert.equal(pass.state, "passed");
		assert.equal(pass.passed, 2);
		assert.equal(pass.pending, 1);
		assert.equal(report.selection.grep, "/SYNC PASSES|this\\.skip/i");
	},
);

test(
	"bridge.js iframe path works in a browser page: run/inventory/last + env forwarding",
	{ skip: !browserPath && "no installed Chromium-family browser" },
	async (t) => {
		const fixture = makeBrowserFixture({
			modules: [
				mod("vs/base/test/common/pass.test", "common", {
					host: host(true, { node: true }),
				}),
				mod("vs/base/test/common/parent-env.test", "common", {
					host: host(true, { node: true }),
				}),
			],
		});
		t.after(() => fixture.cleanup());

		fs.writeFileSync(
			path.join(fixture.vsDir, "base/test/common/parent-env.test.js"),
			`
import assert from 'assert';
suite('parent env', () => {
	test('bridge forwards workbench product/package globals to the iframe', () => {
		assert.strictEqual(globalThis._VSCODE_PRODUCT_JSON.nameShort, 'ParentProduct');
		assert.strictEqual(globalThis._VSCODE_PACKAGE_JSON.name, 'parent-pkg');
	});
});
`,
		);
		// Rewrite the manifest module list to include the parent-env module.
		const manifestPath = path.join(
			fixture.vsDir,
			"land-test",
			"manifest.json",
		);
		const manifest = JSON.parse(fs.readFileSync(manifestPath, "utf8"));
		manifest.modules = [
			{
				host: {
					browser: true,
					electron: true,
					electronOnly: false,
					node: true,
				},
				kind: "test",
				layer: "common",
				module: "vs/base/test/common/pass.test",
			},
			{
				host: {
					browser: true,
					electron: true,
					electronOnly: false,
					node: true,
				},
				kind: "test",
				layer: "common",
				module: "vs/base/test/common/parent-env.test",
			},
		];
		fs.writeFileSync(manifestPath, JSON.stringify(manifest, null, 2));
		fs.writeFileSync(
			path.join(fixture.vsDir, "bridge-host.html"),
			[
				"<!doctype html><meta charset='utf-8'><title>bridge host</title>",
				"<script>",
				"window._VSCODE_PRODUCT_JSON = { nameShort: 'ParentProduct' };",
				"window._VSCODE_PACKAGE_JSON = { name: 'parent-pkg' };",
				"</script>",
				"<script type='module'>",
				"import './land-test/bridge.js';",
				"window.__HOST_READY__ = typeof globalThis.__LAND_TEST__?.run === 'function';",
				"</script>",
			].join("\n"),
		);

		const server = await startStaticServer({
			outDir: fixture.vsDir,
			outRoot: fixture.root,
			repoRoot: REPO_ROOT,
		});
		const session = await launchHeadlessBrowser({ browserPath });
		t.after(async () => {
			await session.close().catch(() => {});
			await server.close().catch(() => {});
		});

		const navigation = await session.send("Page.navigate", {
			url: `${server.url}/vs/bridge-host.html`,
		});
		assert.equal(navigation.errorText, undefined);

		let ready = false;
		for (let attempt = 0; attempt < 200 && !ready; attempt++) {
			try {
				const check = await session.send("Runtime.evaluate", {
					expression: "window.__HOST_READY__ === true",
					returnByValue: true,
				});
				ready = check.result?.value === true;
			} catch {
				// navigation in progress
			}
			if (!ready) {
				await new Promise((resolve) => setTimeout(resolve, 25));
			}
		}
		assert.equal(ready, true, "bridge host page did not load bridge.js");

		const evaluate = async (expression) => {
			const response = await session.send(
				"Runtime.evaluate",
				{
					awaitPromise: true,
					expression,
					returnByValue: true,
				},
				60_000,
			);
			if (response.exceptionDetails) {
				throw new Error(
					response.exceptionDetails.exception?.description ??
						response.exceptionDetails.text,
				);
			}
			return response.result?.value;
		};

		const inventory = await evaluate(
			"globalThis.__LAND_TEST__.inventory()",
		);
		assert.equal(inventory.schema, 2);
		assert.equal(inventory.modules.length, 2);

		const parentReport = await evaluate(
			"globalThis.__LAND_TEST__.run('vs/base/test/common/parent-env.test', { timeout_ms: 20000 })",
		);
		assert.equal(
			parentReport.state,
			"passed",
			parentReport.error ?? JSON.stringify(parentReport.failures),
		);
		assert.equal(parentReport.host, "workbench-iframe");
		assert.equal(parentReport.passed, 1);

		const passReport = await evaluate(
			"globalThis.__LAND_TEST__.run('vs/base/test/common/pass.test', { include_tests: true, timeout_ms: 20000 })",
		);
		assert.equal(passReport.state, "passed");
		assert.equal(passReport.passed, 5);
		assert.equal(passReport.pending, 2);
		assert.equal(passReport.tests.length, 7);

		const last = await evaluate("globalThis.__LAND_TEST__.last()");
		assert.equal(last.module, "vs/base/test/common/pass.test");
		assert.equal(last.state, "passed");

		const bad = await evaluate(
			"globalThis.__LAND_TEST__.run('../etc/passwd')",
		);
		assert.equal(bad.state, "errored");
		assert.match(bad.error, /invalid module id/);
	},
);

test("staging is opt-in: missing harness yields a clear lane error, no files copied", async () => {
	const fixture = makeFixture({
		files: browserFixtureFiles,
		modules: [
			mod("vs/base/test/common/pass.test", "common", {
				host: host(true),
			}),
		],
		schema: 2,
	});
	try {
		assert.equal(
			fs.existsSync(path.join(fixture.vsDir, "land-test", "vendor")),
			false,
		);
		const result = await runBrowserLane({
			env: {},
			out: fixture.vsDir,
			repoRoot: REPO_ROOT,
		});
		assert.equal(result.exitCode, 1);
		assert.match(result.report.errors.join("\n"), /harness is not staged/);
		const entry = result.report.modules[0];
		assert.equal(entry.state, "error");
		assert.match(entry.failures[0].message, /harness is not staged/);
		assert.equal(
			fs.existsSync(path.join(fixture.vsDir, "land-test", "vendor")),
			false,
		);
	} finally {
		fixture.cleanup();
	}
});

test("harness file list covers every staged asset and excludes docs/self-tests", () => {
	assert.ok(HARNESS_FILES.includes("vendor/mocha.js"));
	assert.ok(HARNESS_FILES.includes("vendor/sinon-test-es.js"));
	assert.equal(HARNESS_FILES.includes("README.md"), false);
	assert.equal(HARNESS_FILES.includes("selftest.mjs"), false);
	const fixture = makeFixture({ modules: [] });
	try {
		assert.equal(
			missingHarnessFiles(fixture.vsDir).length,
			HARNESS_FILES.length,
		);
		const copied = stageHarness(fixture.vsDir);
		assert.deepEqual(copied, [...HARNESS_FILES]);
		assert.deepEqual(missingHarnessFiles(fixture.vsDir), []);
	} finally {
		fixture.cleanup();
	}
});

test("stageHarness is write-if-changed: identical assets are not recopied and stale ones are restored", () => {
	const fixture = makeFixture({ modules: [] });
	try {
		stageHarness(fixture.vsDir);
		const target = path.join(fixture.vsDir, "land-test");
		const unchanged = path.join(target, "harness.html");
		const stale = path.join(target, "vendor", "mocha.js");
		const past = new Date("2000-01-01T00:00:00.000Z");

		// Backdate both files; a skipped copy leaves the mtime untouched.
		fs.utimesSync(unchanged, past, past);
		fs.writeFileSync(stale, "stale vendor bytes", "utf8");
		fs.utimesSync(stale, past, past);

		const copied = stageHarness(fixture.vsDir);

		assert.deepEqual(copied, [...HARNESS_FILES]);
		assert.equal(
			fs.statSync(unchanged).mtimeMs,
			past.getTime(),
			"byte-identical harness asset must not be recopied",
		);
		assert.notEqual(
			fs.readFileSync(stale, "utf8"),
			"stale vendor bytes",
			"changed/stale harness asset must be overwritten",
		);
		assert.deepEqual(missingHarnessFiles(fixture.vsDir), []);
	} finally {
		fixture.cleanup();
	}
});
