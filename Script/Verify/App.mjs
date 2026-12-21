#!/usr/bin/env node
// Script/Verify/App.mjs - derived UI verification for a running Land app bundle.
//
// Usage: node Script/Verify/App.mjs [--launch <binary>] [--debug http://127.0.0.1:9933]
//        [--log <file>] [--preset <Minimal|Static|Server|...>] [--pid <n>]
//        [--sidecars none|node] [--json]
import { execSync, spawn } from "node:child_process";
import { readFileSync } from "node:fs";

const Arg = (name, fallback) => {
	const i = process.argv.indexOf(`--${name}`);
	return i >= 0 &&
		process.argv[i + 1] &&
		!process.argv[i + 1].startsWith("--")
		? process.argv[i + 1]
		: fallback;
};
const Has = (name) => process.argv.includes(`--${name}`);

const Debug = Arg("debug", "http://127.0.0.1:9933").replace(/\/$/, "");
const LogPath = Arg("log", "");
const Preset = Arg("preset", "");
const Pid = Arg("pid", "");
const Sidecars = Arg("sidecars", "");
const LaunchPath = Arg("launch", "");
const JsonOut = Has("json");

// `--launch <binary>`: the harness owns the app process: starts it with the
// debug facility, waits for `/health`, and kills it on exit.
let Launched = null;
let EffectiveLog = LogPath;
let EffectivePid = Pid;
if (LaunchPath) {
	EffectiveLog = LogPath || `/tmp/app-verify-${Date.now()}.log`;
	const out = (await import("node:fs")).openSync(EffectiveLog, "w");
	Launched = spawn(LaunchPath, [], {
		detached: false,
		env: { ...process.env, DebugServer: "1", Inspect: "1", Trace: "all" },
		stdio: ["ignore", out, out],
	});
	EffectivePid = String(Launched.pid);
	const deadline = Date.now() + 30000;
	let ready = false;
	while (Date.now() < deadline) {
		try {
			const r = await fetch(`${Debug}/health`);
			if (r.status === 200) {
				ready = true;
				break;
			}
		} catch (e) {}
		await new Promise((r) => setTimeout(r, 500));
	}
	if (!ready)
		console.error(
			"warning: debug server did not answer /health within 30s",
		);
	// Wait for the page to actually load and mount: health answers before the
	// window finishes navigating. Poll readyState + workbench presence.
	const pageDeadline = Date.now() + 45000;
	let mounted = false;
	while (Date.now() < pageDeadline) {
		try {
			const probe =
				"JSON.stringify({rs:document.readyState,wb:!!document.querySelector('.monaco-workbench'),t:(document.body&&document.body.innerText||'').length})";
			const r = await fetch(
				`${Debug}/eval?js=${encodeURIComponent(probe)}`,
			);
			const j = await r.json();
			const v = JSON.parse(j.result || "{}");
			if (v.rs === "complete" && (v.wb || v.t > 0)) {
				mounted = true;
				break;
			}
		} catch (e) {}
		await new Promise((r) => setTimeout(r, 700));
	}
	if (!mounted) console.error("warning: workbench did not mount within 45s");
	await new Promise((r) => setTimeout(r, 1200));
}
const StopLaunched = () => {
	if (Launched && Launched.pid) {
		try {
			process.kill(Launched.pid, "SIGTERM");
		} catch (e) {}
	}
};
process.on("exit", StopLaunched);

const Get = async (path) => {
	const r = await fetch(`${Debug}${path}`);
	const t = await r.text();
	return { status: r.status, text: t };
};

const EvalJS = async (js) => {
	const r = await Get(`/eval?js=${encodeURIComponent(js)}`);
	if (r.status !== 200)
		throw new Error(`eval ${r.status}: ${r.text.slice(0, 200)}`);
	const j = JSON.parse(r.text);
	if (j.error) throw new Error(`eval error: ${j.error}`);
	return j.result;
};

// ---------- derived resource crawler (runs inside the page, sync XHR) ----------
const CRAWLER = String.raw`
(() => {
	const out = { doc: location.href, origin: location.origin, nodes: {}, failures: [], htmlFallbacks: [], via: {}, count: 0, queueLeft: 0, limit: 500 };
	const visited = {};
	const queue = [location.href];
	const abs = (u, base) => { try { return new URL(u, base).href; } catch (e) { return null; } };
	const get = (u) => {
		try { const x = new XMLHttpRequest(); x.open("GET", u, false); x.send(); return { status: x.status, ct: x.getResponseHeader("content-type") || "", text: x.responseText || "" }; }
		catch (e) { return { error: String(e) }; }
	};
	const extract = (kind, text, base) => {
		const refs = new Set();
		const add = (u) => {
			if (!u) return;
			const s = String(u).trim();
			if (!s || /^(data:|blob:|javascript:|about:|#|mailto:)/i.test(s)) return;
			const a = abs(s, base);
			if (a) refs.add(a);
		};
		if (kind === "html") {
			for (const m of text.matchAll(/<(?:script|img|iframe|source|link|audio|video)\b[^>]*?\b(?:src|href)\s*=\s*["']([^"']+)["']/gi)) add(m[1]);
			for (const m of text.matchAll(/["']([^"'\s]+\.(?:js|mjs|css|json|png|svg|woff2?|wasm)(?:\?[^"'\s]*)?)["']/gi)) add(m[1]);
		} else if (kind === "css") {
			for (const m of text.matchAll(/url\(\s*["']?([^"')]+)["']?\s*\)/gi)) add(m[1]);
			for (const m of text.matchAll(/@import\s+["']([^"']+)["']/gi)) add(m[1]);
		} else if (kind === "js") {
			for (const m of text.matchAll(/(?:import|export)\s+(?:[^;]*?\sfrom\s*)?["']([^"']+)["']/g)) add(m[1]);
			for (const m of text.matchAll(/\bimport\s*\(\s*["']([^"']+)["']\s*\)/g)) add(m[1]);
			for (const m of text.matchAll(/\bnew\s+URL\s*\(\s*["']([^"']+)["']\s*,\s*import\.meta\.url\s*\)/g)) add(m[1]);
			for (const m of text.matchAll(/\bimportScripts\s*\(\s*["']([^"']+)["']\s*\)/g)) add(m[1]);
		}
		return Array.from(refs);
	};
	const kindOf = (u, ct) => {
		const p = (u.split("?")[0].split("#")[0].split(".").pop() || "").toLowerCase();
		if (p === "js" || p === "mjs" || p === "cjs") return "js";
		if (p === "css") return "css";
		if (p === "html" || p === "htm" || p === "") return "html";
		if (p === "json") return "json";
		if (/html/i.test(ct)) return "html";
		if (/javascript|ecmascript/i.test(ct)) return "js";
		if (/css/i.test(ct)) return "css";
		return "other";
	};
	while (queue.length && out.count < out.limit) {
		const u = queue.shift();
		if (visited[u]) continue;
		visited[u] = 1;
		out.count++;
		const r = get(u);
		const node = { url: u, status: r.status || 0, ct: r.ct || "", len: (r.text || "").length, kind: "other" };
		if (r.error) { node.error = r.error; out.failures.push({ url: u, error: r.error }); out.nodes[u] = node; continue; }
		const head = (r.text || "").trimStart().slice(0, 120).toLowerCase();
		const kind = kindOf(u, r.ct || "");
		node.kind = kind;
		const looksHtml = head.startsWith("<!doctype") || head.startsWith("<html") || head.startsWith("<head") || head.startsWith("<body") || head.startsWith("<script") || head.startsWith("<div") || head.startsWith("<!--");
		node.looksHtml = looksHtml;
		if (kind !== "html" && looksHtml) out.htmlFallbacks.push({ url: u, kind, head: head.slice(0, 80) });
		if (kind === "css" && !(r.text || "").includes("{")) out.failures.push({ url: u, error: "css without rules" });
		if (kind === "json") { try { JSON.parse(r.text); } catch (e) { out.failures.push({ url: u, error: "invalid json" }); } }
		if (kind === "js" || kind === "css" || kind === "html") {
			for (const ref of extract(kind, r.text || "", u)) {
				if (!visited[ref]) {
					if (!(ref in out.via)) out.via[ref] = u;
					queue.push(ref);
				}
			}
		}
		out.nodes[u] = node;
	}
	out.queueLeft = queue.length;
	return JSON.stringify(out);
})()
`;

// ---------- runtime snapshot (DOM / styles / parts) ----------
const SNAPSHOT = String.raw`
(() => {
	const cs = (el) => el ? getComputedStyle(el) : null;
	const wb = document.querySelector(".monaco-workbench");
	const wbRect = wb ? wb.getBoundingClientRect() : null;
	const rootStyle = cs(document.documentElement);
	let vscodeVars = 0;
	try { for (let i = 0; i < rootStyle.length; i++) { if (rootStyle[i].startsWith("--vscode")) vscodeVars++; } } catch (e) {}
	const sheets = [];
	let totalRules = 0;
	for (const s of document.styleSheets) {
		let rules = -1;
		try { rules = s.cssRules.length; } catch (e) { rules = -2; }
		if (rules > 0) totalRules += rules;
		sheets.push({ href: s.href || null, rules });
	}
	const emptyHrefSheets = sheets.filter((s) => s.href && s.rules <= 0).map((s) => s.href);
	const parts = Array.from(document.querySelectorAll('[class*="part"],[class*="activitybar"],[class*="statusbar"],[class*="sidebar"],[class*="editor"]'))
		.filter((el) => { const r = el.getBoundingClientRect(); return r.width > 0 && r.height > 0; });
	return JSON.stringify({
		readyState: document.readyState,
		title: document.title,
		viewport: { w: window.innerWidth, h: window.innerHeight },
		workbench: wb ? {
			position: cs(wb).position,
			display: cs(wb).display,
			w: wbRect.width,
			h: wbRect.height,
			bg: cs(wb).backgroundColor,
		} : null,
		bodyBg: cs(document.body).backgroundColor,
		bodyColor: cs(document.body).color,
		vscodeVars,
		sheetCount: sheets.length,
		totalRules,
		emptyHrefSheets,
		partCount: parts.length,
		textLen: (document.body.innerText || "").length,
	});
})()
`;

const checks = [];
const add = (name, pass, detail) =>
	checks.push({ detail: detail || "", name, pass: Boolean(pass) });

let health;
try {
	const r = await Get("/health");
	health = JSON.parse(r.text);
	add(
		"health",
		r.status === 200 && health.pid && health.layer === "mountain",
		`status=${r.status} pid=${health.pid} layer=${health.layer}`,
	);
} catch (e) {
	add("health", false, String(e));
}

let snap = {};
let graph = {};
try {
	const rawSnap = await EvalJS(SNAPSHOT);
	snap = JSON.parse(rawSnap);
	add(
		"document",
		Boolean(snap.readyState) && Boolean(snap.title),
		`readyState=${snap.readyState} title=${JSON.stringify(snap.title)}`,
	);
} catch (e) {
	add("document", false, String(e));
}

try {
	const rawGraph = await EvalJS(CRAWLER);
	graph = JSON.parse(rawGraph);
	const nodes = Object.values(graph.nodes || {});
	const jsBad = nodes.filter((n) => n.kind === "js" && n.looksHtml);
	const cssBad = nodes.filter((n) => n.kind === "css" && n.looksHtml);
	add(
		"resources.fetched",
		(graph.failures || []).length === 0,
		`${nodes.length} node(s); failures=${JSON.stringify((graph.failures || []).slice(0, 8))}`,
	);
	add(
		"resources.no_html_fallback",
		(graph.htmlFallbacks || []).length === 0,
		`htmlFallbacks=${JSON.stringify((graph.htmlFallbacks || []).slice(0, 10))}`,
	);
	add(
		"resources.js_parse",
		jsBad.length === 0,
		`jsBad=${JSON.stringify(jsBad.slice(0, 8).map((n) => n.url || n))}`,
	);
	add(
		"resources.css_parse",
		cssBad.length === 0,
		`cssBad=${JSON.stringify(cssBad.slice(0, 8).map((n) => n.url || n))}`,
	);
} catch (e) {
	add("resources.fetched", false, String(e));
}

if (snap.workbench !== undefined) {
	add(
		"dom.workbench",
		Boolean(snap.workbench),
		`workbench=${JSON.stringify(snap.workbench)}`,
	);
	if (snap.workbench) {
		const vw = snap.viewport.w,
			vh = snap.viewport.h;
		const cover =
			snap.workbench.w >= vw * 0.9 && snap.workbench.h >= vh * 0.9;
		add(
			"dom.layout",
			cover,
			`pos=${snap.workbench.position} rect=${Math.round(snap.workbench.w)}x${Math.round(snap.workbench.h)} viewport=${vw}x${vh}`,
		);
	} else add("dom.layout", false, "no workbench");
	add("dom.parts", snap.partCount >= 3, `parts=${snap.partCount}`);
	add("dom.text", snap.textLen > 50, `textLen=${snap.textLen}`);
	add(
		"style.sheets",
		snap.totalRules > 0 && (snap.emptyHrefSheets || []).length === 0,
		`sheets=${snap.sheetCount} totalRules=${snap.totalRules} emptyHrefSheets=${JSON.stringify(snap.emptyHrefSheets)}`,
	);
	const bgOk =
		(snap.bodyBg &&
			snap.bodyBg !== "rgba(0, 0, 0, 0)" &&
			snap.bodyBg !== "transparent") ||
		(snap.workbench &&
			snap.workbench.bg &&
			snap.workbench.bg !== "rgba(0, 0, 0, 0)");
	add(
		"style.theme",
		snap.vscodeVars > 0 && bgOk,
		`--vscode vars=${snap.vscodeVars} bodyBg=${snap.bodyBg} workbenchBg=${snap.workbench ? snap.workbench.bg : "n/a"}`,
	);
}

try {
	const r = await Get("/console");
	const outer = JSON.parse(r.text);
	const logs = JSON.parse(outer.logs || "[]");
	const errors = logs.filter(
		(e) => (e.level || "").toLowerCase() === "error",
	);
	const Fatal =
		/Unexpected token '<'|Refused to create a TrustedTypePolicy|violates the following Content Security Policy|Failed to load resource|net::ERR|Uncaught|ERR_/i;
	const fatal = logs.filter((e) => Fatal.test((e.messages || []).join(" ")));
	add(
		"console.errors",
		errors.length === 0,
		`${errors.length} error(s) of ${logs.length} log(s): ${JSON.stringify(errors.slice(0, 6).map((e) => (e.messages || []).join(" ").slice(0, 140)))}`,
	);
	add(
		"console.fatal_signatures",
		fatal.length === 0,
		`${fatal.length} fatal: ${JSON.stringify(fatal.slice(0, 6).map((e) => (e.messages || []).join(" ").slice(0, 140)))}`,
	);
} catch (e) {
	add("console.errors", false, String(e));
}

if (EffectiveLog) {
	try {
		const text = readFileSync(EffectiveLog, "utf8");
		if (Preset) {
			const re = new RegExp(`Route=${Preset}\\b`);
			add("route.banner", re.test(text), `looking for Route=${Preset}`);
		}
		const ipc = (text.match(/DEV:IPC/g) || []).length;
		const ipcFailLines = text
			.split("\n")
			.filter((l) => l.includes("ok=false"));
		const ipcFailNames = ipcFailLines.map(
			(l) =>
				(l.match(/done: (\S+) ok=false/) || [])[1] ||
				l.trim().slice(0, 60),
		);
		add(
			"ipc.activity",
			ipc > 0 && ipcFailLines.length === 0,
			`DEV:IPC=${ipc} ok=false=${ipcFailLines.length} ${JSON.stringify(ipcFailNames.slice(0, 8))}`,
		);
	} catch (e) {
		add("route.banner", false, `log read failed: ${e}`);
	}
}

if (EffectivePid && Sidecars) {
	try {
		let out = "";
		try {
			out = execSync(`pgrep -P ${EffectivePid} 2>/dev/null || true`, {
				encoding: "utf8",
			}).trim();
		} catch (e) {}
		const kids = out
			? out
					.split(/\s+/)
					.filter(Boolean)
					.map((p) => {
						try {
							return execSync(`ps -o command= -p ${p}`, {
								encoding: "utf8",
							}).trim();
						} catch (e) {
							return "";
						}
					})
					.filter(Boolean)
			: [];
		const hasNode = kids.some(
			(c) => /(^|\/)node( |$)/.test(c) || /serve\.js/.test(c),
		);
		const ok = Sidecars === "node" ? hasNode : !hasNode;
		add(
			"sidecars",
			ok,
			`expected=${Sidecars} children=${JSON.stringify(kids)}`,
		);
	} catch (e) {
		add("sidecars", false, String(e));
	}
}

const failed = checks.filter((c) => !c.pass);
const chainOf = (url) => {
	const out = [url];
	let cur = url;
	for (let i = 0; i < 12 && graph.via && graph.via[cur]; i++) {
		cur = graph.via[cur];
		out.push(cur);
	}
	return out.reverse();
};
if (JsonOut) {
	console.log(
		JSON.stringify(
			{
				checks,
				graph: {
					count: graph.count,
					failures: graph.failures,
					htmlFallbacks: graph.htmlFallbacks,
					queueLeft: graph.queueLeft,
					via: graph.via,
				},
				snapshot: snap,
			},
			null,
			2,
		),
	);
} else {
	console.log(`App verification - ${Debug}`);
	for (const c of checks)
		console.log(
			`${c.pass ? "PASS" : "FAIL"}  ${c.name.padEnd(28)} ${c.detail}`,
		);
	if (graph.nodes) {
		console.log(
			`\nresource graph: ${graph.count} node(s) visited, ${graph.queueLeft} queued, ${(graph.htmlFallbacks || []).length} html fallback(s), ${(graph.failures || []).length} failure(s)`,
		);
		const bad = [
			...(graph.htmlFallbacks || []).map((x) => ({
				...x,
				why: "html fallback",
			})),
			...(graph.failures || []).map((x) => ({ ...x, why: x.error })),
		];
		for (const b of bad.slice(0, 20))
			console.log(`  ${b.why}: ${chainOf(b.url).join(" -> ")}`);
	}
	console.log(
		`\n${failed.length === 0 ? "ALL CHECKS PASS" : `${failed.length} CHECK(S) FAILED`}`,
	);
}
process.exit(failed.length === 0 ? 0 : 1);