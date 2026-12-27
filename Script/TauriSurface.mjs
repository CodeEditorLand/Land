/**
 * Shared, dependency-free model for Mountain's Tauri security surface.
 *
 * ## Sources of truth
 *
 * - App commands: the `generate_handler![...]` block in Mountain's
 *   `Binary/Main/Entry/Window/Build.rs`. Each registered handler is resolved
 *   to its `#[tauri::command]` definition; the wire name is `rename = "..."`
 *   when the attribute carries one, otherwise the Rust function name.
 * - Capability policy: `Element/Mountain/Configuration/TauriSecurity.json`.
 * - Webview plugin usage: authored TypeScript/JavaScript under the
 *   descriptor's `webviewSources` (`@tauri-apps/api/*` imports, literal
 *   `plugin:<name>|<command>` invocations, and Tauri's injected drag-region
 *   script when a source stamps `data-tauri-drag-region`).
 * - CSP: `Element/Mountain/tauri.conf.json` (`app.security.csp`).
 * - MIME: `Substrate/Hosted/Source/MIME/FromExtension.rs` (`ROWS`).
 *
 * ## What is derived
 *
 * - `Element/Mountain/permissions/default.toml`: `commands.allow` from the
 *   resolved command wire names.
 * - `Element/Mountain/capabilities/<name>.json`: permissions from the
 *   required webview plugin commands plus the descriptor's `appPermissions`.
 *
 * Nothing here writes files; `GenerateTauriSurface.mjs` writes and
 * `VerifyTauriSurface.mjs` checks freshness, ACL validity, CSP shape and the
 * static MIME table.
 */
import {
	existsSync,
	readFileSync,
	readdirSync,
	statSync,
} from "node:fs";
import { dirname, extname, join, relative, resolve, sep } from "node:path";
import { fileURLToPath } from "node:url";
import { isDeepStrictEqual } from "node:util";

export const REPO_ROOT = resolve(dirname(fileURLToPath(import.meta.url)), "..");

export const PATHS = {
	descriptor: "Element/Mountain/Configuration/TauriSecurity.json",
	permissions: "Element/Mountain/permissions/default.toml",
	capabilitiesDir: "Element/Mountain/capabilities",
	mountainSource: "Element/Mountain/Configuration/Source",
	corePermissions:
		"Dependency/Tauri/Dependency/Tauri/crates/tauri/permissions",
	pluginPermissions:
		"Dependency/Tauri/Dependency/PluginsWorkspace/plugins",
	tauriConfigs: {
		base: "Element/Mountain/tauri.conf.json",
		prod: "Element/Mountain/tauri.conf.prod.json",
		store: "Element/Mountain/tauri.microsoftstore.conf.json",
	},
};

const CORE_PLUGINS = new Set([
	"app",
	"event",
	"image",
	"menu",
	"path",
	"resources",
	"tray",
	"webview",
	"window",
]);

const SOURCE_EXTENSIONS = new Set([
	".ts",
	".tsx",
	".cts",
	".js",
	".mjs",
	".cjs",
	".astro",
	".html",
	".vue",
	".svelte",
]);

const SKIP_DIRECTORIES = new Set([
	"Generated",
	"Test",
	"Tests",
	"Target",
	"node_modules",
	"Documentation",
	".git",
	"__snapshots__",
]);

const CSP_DIRECTIVES = new Set([
	"base-uri",
	"block-all-mixed-content",
	"child-src",
	"connect-src",
	"default-src",
	"font-src",
	"form-action",
	"frame-ancestors",
	"frame-src",
	"img-src",
	"manifest-src",
	"media-src",
	"navigate-to",
	"object-src",
	"plugin-types",
	"prefetch-src",
	"report-to",
	"report-uri",
	"require-trusted-types-for",
	"sandbox",
	"script-src",
	"script-src-attr",
	"script-src-elem",
	"style-src",
	"style-src-attr",
	"style-src-elem",
	"trusted-types",
	"upgrade-insecure-requests",
	"worker-src",
]);

const CSP_KEYWORDS =
	/^'(?:self|none|unsafe-inline|unsafe-eval|unsafe-hashes|strict-dynamic|report-sample|wasm-unsafe-eval|unsafe-allow-redirects)'$/;

const CSP_HASH_OR_NONCE = /^'(?:nonce|sha256|sha384|sha512)-[A-Za-z0-9+/=_-]+'$/;

const CSP_SCHEME = /^[a-z][a-z0-9+.-]*:$/i;

const CSP_HOST =
	/^(?:[a-z][a-z0-9+.-]*:\/\/)?(?:\*\.)?[a-z0-9](?:[a-z0-9.-]*[a-z0-9])?(?::(?:\*|\d{1,5}))?(?:\/[^\s]*)?$/i;

const LOOPBACK_HOSTS = new Set(["localhost", "127.0.0.1", "[::1]"]);

const read = (repoRoot, relativePath) =>
	readFileSync(join(repoRoot, relativePath), "utf8");

const toPosix = (value) => value.split(sep).join("/");

/**
 * Recursively list files under `root` with one of `extensions`, skipping
 * generated/test/build directories. Deterministic slash-normalised order.
 */
export function walkFiles(root, extensions, skipDirectories = SKIP_DIRECTORIES) {
	const found = [];
	const visit = (directory) => {
		for (const entry of readdirSync(directory).sort()) {
			const full = join(directory, entry);
			const stat = statSync(full);
			if (stat.isDirectory()) {
				if (!skipDirectories.has(entry)) visit(full);
				continue;
			}
			if (!stat.isFile()) continue;
			if (!extensions.has(extname(entry))) continue;
			if (/\.(?:test|spec)\.[^.]+$/.test(entry)) continue;
			found.push(full);
		}
	};
	visit(root);
	return found;
}

/**
 * Parse the `generate_handler![...]` block into handler entries.
 * Each entry keeps the full Rust path and the feature names of preceding
 * `#[cfg(feature = "...")]` attributes.
 */
export function parseGenerateHandler(source) {
	const marker = "generate_handler![";
	const markerIndex = source.indexOf(marker);
	if (markerIndex === -1) throw new Error("generate_handler![ not found");

	const open = source.indexOf("[", markerIndex);
	let depth = 0;
	let close = -1;
	for (let index = open; index < source.length; index += 1) {
		const character = source[index];
		if (character === "[") depth += 1;
		else if (character === "]") {
			depth -= 1;
			if (depth === 0) {
				close = index;
				break;
			}
		}
	}
	if (close === -1) throw new Error("generate_handler![ is not closed");

	const block = source.slice(open + 1, close);
	const segments = [];
	let current = "";
	let bracket = 0;
	let parenthesis = 0;
	for (const character of block) {
		if (character === "[") bracket += 1;
		else if (character === "]") bracket -= 1;
		else if (character === "(") parenthesis += 1;
		else if (character === ")") parenthesis -= 1;
		if (character === "," && bracket === 0 && parenthesis === 0) {
			segments.push(current);
			current = "";
		} else {
			current += character;
		}
	}
	if (current.trim()) segments.push(current);

	const commands = [];
	for (const segment of segments) {
		let text = segment.replace(/\/\/[^\n]*/g, " ");
		const cfg = [
			...text.matchAll(
				/#\[\s*cfg\s*\(\s*feature\s*=\s*"([^"]+)"\s*\)\s*\]/g,
			),
		].map((match) => match[1]);
		text = text.replace(/#\[[^\]]*\]/g, " ").trim();
		if (!text) continue;
		const path = text.replace(/\s+/g, "");
		const fn = path.split("::").pop();
		if (!/^[A-Za-z_][A-Za-z0-9_]*$/.test(fn ?? "")) {
			throw new Error(`Unrecognised generate_handler! entry: ${text}`);
		}
		commands.push({ fn, path, cfg });
	}
	return commands;
}

/**
 * Index every `#[tauri::command]` definition under Mountain's source tree by
 * Rust function name, recording its wire name (`rename = "..."` wins).
 */
export function indexTauriCommands(sourceRoot) {
	const index = new Map();
	const files = walkFiles(sourceRoot, new Set([".rs"]), new Set(["Generated", "Test", "Documentation", "Target"]));
	for (const file of files) {
		const text = readFileSync(file, "utf8");
		if (!/\[(?:tauri::)?command\b/.test(text)) continue;
		const pattern =
			/#\[\s*(?:tauri::)?command(?:\s*\(([^)]*)\))?\s*\]\s*(?:(?:\/\/\/[^\n]*|#\[[^\]]*\])\s*)*(?:pub(?:\s*\([^)]*\))?\s+)?(?:async\s+)?fn\s+([A-Za-z_][A-Za-z0-9_]*)/g;
		for (const match of text.matchAll(pattern)) {
			const argumentsText = match[1] ?? "";
			const fn = match[2];
			const rename = argumentsText.match(/\brename\s*=\s*"([^"]+)"/);
			const wire = rename ? rename[1] : fn;
			if (!index.has(fn)) index.set(fn, []);
			index.get(fn).push({
				wire,
				file: toPosix(relative(REPO_ROOT, file)),
			});
		}
	}
	return index;
}

/**
 * Resolve every registered handler entry to its wire command name.
 */
export function resolveRegisteredCommands(repoRoot, commandSources) {
	const index = indexTauriCommands(join(repoRoot, PATHS.mountainSource));
	const registered = [];
	for (const sourceRelative of commandSources) {
		const source = read(repoRoot, sourceRelative);
		for (const entry of parseGenerateHandler(source)) {
			const definitions = index.get(entry.fn);
			if (!definitions || definitions.length === 0) {
				throw new Error(
					`${sourceRelative}: no #[tauri::command] definition found for registered handler ${entry.fn}`,
				);
			}
			const wires = [...new Set(definitions.map((definition) => definition.wire))];
			if (wires.length !== 1) {
				throw new Error(
					`${sourceRelative}: handler ${entry.fn} resolves to conflicting wire names: ${wires.join(", ")}`,
				);
			}
			registered.push({
				fn: entry.fn,
				wire: wires[0],
				cfg: entry.cfg,
				path: entry.path,
			});
		}
	}
	return registered;
}

/**
 * Render the generated app-permission file from the registered commands.
 */
export function renderPermissionsToml(commands) {
	const wireNames = [...new Set(commands.map((command) => command.wire))].sort(
		(left, right) => (left < right ? -1 : left > right ? 1 : 0),
	);
	const lines = [
		"# Mountain app-level Tauri command permissions.",
		"#",
		"# GENERATED FILE - do not edit by hand. Regenerate with:",
		"#   node Script/GenerateTauriSurface.mjs",
		"#",
		"# Source of truth: the `generate_handler![...]` block in",
		"# `Element/Mountain/Configuration/Source/Binary/Main/Entry/Window/Build.rs`.",
		"# The generator resolves each registered handler to its `#[tauri::command]`",
		"# definition and uses the wire name (`rename = \"...\"` when present, the",
		"# Rust fn name otherwise). `#[cfg(feature = ...)]`-gated handlers are listed",
		"# unconditionally: an allow entry for a command absent from the current",
		"# build is inert, and listing it keeps feature-enabled builds working.",
		"# Tauri's ACL matches wire names verbatim (`commands.allow`).",
		"#",
		"# The aggregate `default` permission set is what `capabilities/default.json`",
		"# references via the bare \"default\" entry.",
		"",
		"[default]",
		'description = "Allow every Mountain app-defined Tauri command from any window served by the localhost plugin."',
		'permissions = ["allow-mountain-commands"]',
		"",
		"[[permission]]",
		'identifier = "allow-mountain-commands"',
		'description = "Aggregate allow-list for every #[tauri::command] registered by Mountain; generated from Configuration/Source/Binary/Main/Entry/Window/Build.rs."',
		"commands.allow = [",
		...wireNames.map((name) => `\t"${name}",`),
		"]",
		"",
	];
	return lines.join("\n");
}

/**
 * Parse the generated/app-permission TOML into its aggregate permissions,
 * declared identifiers and `commands.allow` list.
 */
export function parsePermissionsToml(text) {
	const allowMatch = text.match(/commands\.allow\s*=\s*\[([\s\S]*?)\]/);
	const allow = allowMatch
		? [...allowMatch[1].matchAll(/"([^"]+)"/g)].map((match) => match[1])
		: [];
	const identifiers = [
		...text.matchAll(/^\s*identifier\s*=\s*"([^"]+)"/gm),
	].map((match) => match[1]);
	const defaultSection = text.match(/^\[default\]\s*$([\s\S]*?)(?=^\[|$)/m);
	const aggregatePermissions = defaultSection
		? [...defaultSection[1].matchAll(/"([^"]+)"/g)].map((match) => match[1])
		: [];
	return { allow, identifiers, aggregatePermissions };
}

/**
 * Parse a vendored Tauri permission `reference.md` for one plugin namespace.
 * Returns the valid identifiers plus the identifiers implied by its
 * `default` permission set.
 */
export function parsePermissionReference(text, namespace) {
	const identifiers = new Set([`${namespace}:default`]);
	for (const match of text.matchAll(/`([^`\n]+)`/g)) {
		const identifier = match[1].trim();
		if (identifier.startsWith(`${namespace}:`)) identifiers.add(identifier);
	}
	const defaultSection = text.split(/^## Permission Table/m)[0];
	const defaultIncludes = [
		...defaultSection.matchAll(/^\s*[-*]\s*`([^`]+)`/gm),
	].map((match) =>
		match[1].includes(":") ? match[1] : `${namespace}:${match[1]}`,
	);
	return { namespace, identifiers, defaultIncludes };
}

/**
 * Load the vendored core/plugin permission references plus Mountain's app
 * permissions. Returns `namespaces` keyed by identifier prefix.
 */
export function loadPermissionCatalog(repoRoot) {
	const namespaces = new Map();

	const coreRoot = join(repoRoot, PATHS.corePermissions);
	if (existsSync(coreRoot)) {
		for (const entry of readdirSync(coreRoot).sort()) {
			const reference = join(coreRoot, entry, "autogenerated", "reference.md");
			if (!existsSync(reference)) continue;
			const namespace = `core:${entry}`;
			namespaces.set(
				namespace,
				parsePermissionReference(readFileSync(reference, "utf8"), namespace),
			);
		}
	}

	const pluginRoot = join(repoRoot, PATHS.pluginPermissions);
	if (existsSync(pluginRoot)) {
		for (const entry of readdirSync(pluginRoot).sort()) {
			const reference = join(
				pluginRoot,
				entry,
				"permissions",
				"autogenerated",
				"reference.md",
			);
			if (!existsSync(reference)) continue;
			namespaces.set(
				entry,
				parsePermissionReference(readFileSync(reference, "utf8"), entry),
			);
		}
	}

	const app = new Set();
	const permissionsRoot = join(repoRoot, "Element/Mountain/permissions");
	if (existsSync(permissionsRoot)) {
		for (const entry of readdirSync(permissionsRoot).sort()) {
			if (!entry.endsWith(".toml")) continue;
			const parsed = parsePermissionsToml(
				readFileSync(join(permissionsRoot, entry), "utf8"),
			);
			for (const identifier of parsed.identifiers) app.add(identifier);
			if (/^\[default\]\s*$/m.test(readFileSync(join(permissionsRoot, entry), "utf8"))) {
				app.add("default");
			}
		}
	}

	return { namespaces, app };
}

/**
 * Split a permission identifier into its namespace and local name.
 * Bare names are app permissions; `core:<plugin>:<name>` belongs to a core
 * plugin; `<plugin>:<name>` belongs to an external Tauri plugin.
 */
export function classifyPermission(permission) {
	if (permission.startsWith("core:")) {
		const parts = permission.split(":");
		if (parts.length < 3) return null;
		return {
			namespace: `${parts[0]}:${parts[1]}`,
			local: parts.slice(2).join(":"),
			core: true,
		};
	}
	if (permission.includes(":")) {
		const separator = permission.indexOf(":");
		return {
			namespace: permission.slice(0, separator),
			local: permission.slice(separator + 1),
			core: false,
		};
	}
	return { namespace: null, local: permission, core: false };
}

/**
 * Validate one capability permission list against the catalog.
 * Returns errors plus redundant entries (already implied by a listed
 * `default` aggregate).
 */
export function validateCapabilityPermissions(permissions, catalog) {
	const errors = [];
	const redundant = [];
	const seen = new Set();
	const expandedByAggregate = [];
	for (const permission of permissions) {
		if (seen.has(permission)) errors.push(`duplicate permission "${permission}"`);
		seen.add(permission);
		const classified = classifyPermission(permission);
		if (!classified) {
			errors.push(`malformed permission "${permission}"`);
			continue;
		}
		if (classified.namespace === null) {
			if (!catalog.app.has(classified.local)) {
				errors.push(`unknown app permission "${permission}"`);
			}
			continue;
		}
		const reference = catalog.namespaces.get(classified.namespace);
		if (!reference) {
			errors.push(
				`unknown permission namespace "${classified.namespace}" in "${permission}"`,
			);
			continue;
		}
		if (!reference.identifiers.has(permission)) {
			errors.push(`unknown permission "${permission}"`);
			continue;
		}
		if (classified.local === "default") {
			expandedByAggregate.push({
				aggregate: permission,
				members: new Set(reference.defaultIncludes),
			});
		}
	}
	for (const permission of permissions) {
		for (const { aggregate, members } of expandedByAggregate) {
			if (permission !== aggregate && members.has(permission)) {
				redundant.push({ permission, aggregate });
			}
		}
	}
	return { errors, redundant };
}

const permissionFor = (plugin, command) => {
	const kebab = command.replaceAll("_", "-");
	return CORE_PLUGINS.has(plugin)
		? `core:${plugin}:allow-${kebab}`
		: `${plugin}:allow-${kebab}`;
};

/**
 * Scan one authored source file for Tauri webview API usage. Calls
 * `add(permission, reason)` for every plugin command it requires. Throws on
 * an `@tauri-apps/api/*` module the model does not classify, so new usage is
 * reviewed instead of silently under-granted.
 */
export function scanWebviewSource(source, file, add) {
	for (const match of source.matchAll(
		/["']@tauri-apps\/api\/([a-z0-9-]+)["']/g,
	)) {
		const module = match[1];
		if (module === "core") continue;
		if (module === "event") {
			add(permissionFor("event", "listen"), `${file}: @tauri-apps/api/event`);
			add(permissionFor("event", "unlisten"), `${file}: @tauri-apps/api/event`);
			add(permissionFor("event", "emit"), `${file}: @tauri-apps/api/event`);
			if (/\bemitTo\b|\bemit_to\b/.test(source)) {
				add(permissionFor("event", "emit_to"), `${file}: @tauri-apps/api/event emitTo`);
			}
			continue;
		}
		throw new Error(
			`${file}: unclassified Tauri API import "@tauri-apps/api/${module}"; extend Script/TauriSurface.mjs before granting permissions`,
		);
	}

	for (const match of source.matchAll(/plugin:([a-z0-9-]+)\|([a-z0-9_]+)/g)) {
		add(permissionFor(match[1], match[2]), `${file}: ${match[0]}`);
	}

	// Tauri's injected drag script (crates/tauri/src/window/scripts/drag.js)
	// invokes these two window commands when a drag region is pressed.
	if (source.includes("data-tauri-drag-region")) {
		add(
			permissionFor("window", "start_dragging"),
			`${file}: data-tauri-drag-region`,
		);
		add(
			permissionFor("window", "internal_toggle_maximize"),
			`${file}: data-tauri-drag-region`,
		);
	}
}

/**
 * Derive every webview plugin permission required by authored sources.
 */
export function deriveRequiredPermissions(repoRoot, webviewSources) {
	const required = new Map();
	const add = (permission, reason) => {
		if (!required.has(permission)) required.set(permission, new Set());
		required.get(permission).add(reason);
	};
	for (const sourceRelative of webviewSources) {
		const root = join(repoRoot, sourceRelative);
		if (!existsSync(root)) continue;
		const stat = statSync(root);
		const files = stat.isDirectory()
			? walkFiles(root, SOURCE_EXTENSIONS)
			: [root];
		for (const file of files) {
			const source = readFileSync(file, "utf8");
			scanWebviewSource(source, toPosix(relative(repoRoot, file)), add);
		}
	}
	return required;
}

/**
 * Build the capability JSON object for one descriptor policy entry.
 */
export function buildCapability(name, policy, requiredPermissions) {
	const permissions = [
		...new Set([...requiredPermissions, ...(policy.appPermissions ?? [])]),
	].sort((left, right) => (left < right ? -1 : left > right ? 1 : 0));
	return {
		$schema: policy.schema,
		identifier: name,
		windows: policy.windows,
		remote: policy.remote,
		permissions,
	};
}

const rustString = (value) =>
	`"${String(value)
		.replaceAll("\\", "\\\\")
		.replaceAll('"', '\\"')
		.replaceAll("\n", "\\n")}"`;

/**
 * Render the typed Rust table compiled into Mountain from the same facts as
 * the generated TOML/JSON artifacts.
 */
export function renderTauriSecurityRust({ capability, allowedCommands, csp }) {
	const lines = [
		"// Generated by Script/GenerateTauriSurface.mjs; do not edit.",
		"// Sources: Element/Mountain/Configuration/TauriSecurity.json,",
		"// generate_handler! registrations in Window/Build.rs, and",
		"// app.security.csp in tauri.conf.json.",
		"",
		"/// Capability identifier emitted to `capabilities/<name>.json`.",
		"#[allow(dead_code)]",
		"pub const CAPABILITY_IDENTIFIER: &str = " + `${rustString(capability.identifier)};`,
		"",
		"/// Webview plugin permissions granted by the generated capability.",
		"#[allow(dead_code)]",
		"pub const PERMISSIONS: &[&str] = &[",
		...capability.permissions.map((permission) => `\t${rustString(permission)},`),
		"];",
		"",
		"/// Tauri command wire names allowed by `permissions/default.toml`.",
		"#[allow(dead_code)]",
		"pub const ALLOWED_COMMANDS: &[&str] = &[",
		...allowedCommands.map((name) => `\t${rustString(name)},`),
		"];",
		"",
		"/// Static Content-Security-Policy directives from `tauri.conf.json`.",
		"#[allow(dead_code)]",
		"pub const CSP: &[(&str, &str)] = &[",
		...Object.entries(csp).map(
			([directive, value]) =>
				`\t(${rustString(directive)}, ${rustString(Array.isArray(value) ? value.join(" ") : value)}),`,
		),
		"];",
		"",
	];
	return lines.join("\n");
}

/**
 * Render every generated artifact from the repository's current sources.
 * Returns a map of repo-relative path -> expected file text.
 */
export function renderArtifacts(repoRoot = REPO_ROOT) {
	const descriptor = JSON.parse(read(repoRoot, PATHS.descriptor));
	const commands = resolveRegisteredCommands(repoRoot, descriptor.commandSources);
	const required = deriveRequiredPermissions(repoRoot, descriptor.webviewSources);
	const allowedCommands = [...new Set(commands.map((command) => command.wire))].sort(
		(left, right) => (left < right ? -1 : left > right ? 1 : 0),
	);
	const baseConfig = JSON.parse(read(repoRoot, PATHS.tauriConfigs.base));
	const csp = baseConfig.app?.security?.csp ?? {};
	const artifacts = new Map();
	artifacts.set(PATHS.permissions, renderPermissionsToml(commands));
	const capabilities = new Map();
	for (const [name, policy] of Object.entries(descriptor.capabilities ?? {})) {
		const capability = buildCapability(name, policy, [...required.keys()]);
		capabilities.set(name, capability);
		artifacts.set(
			`${PATHS.capabilitiesDir}/${name}.json`,
			`${JSON.stringify(capability, null, "\t")}\n`,
		);
	}
	const primaryCapability =
		capabilities.get("default") ?? capabilities.values().next().value;
	if (primaryCapability) {
		artifacts.set(
			"Element/Mountain/Configuration/Generated/Tauri/Security.rs",
			renderTauriSecurityRust({ capability: primaryCapability, allowedCommands, csp }),
		);
	}
	return { artifacts, commands, required, descriptor };
}

/**
 * Validate one CSP object (directive -> source list or trusted-types names).
 */
export function validateCsp(csp, label) {
	const errors = [];
	const warnings = [];
	if (!csp || typeof csp !== "object" || Array.isArray(csp)) {
		return { errors: [`${label}: csp must be an object`], warnings };
	}
	for (const [directive, raw] of Object.entries(csp)) {
		if (!CSP_DIRECTIVES.has(directive)) {
			errors.push(`${label}: unknown CSP directive "${directive}"`);
		}
		const value = Array.isArray(raw) ? raw.join(" ") : raw;
		if (typeof value !== "string") {
			errors.push(`${label}: directive "${directive}" must be a string or string array`);
			continue;
		}
		if (directive === "trusted-types") {
			if (!value.trim()) errors.push(`${label}: trusted-types is empty`);
			continue;
		}
		if (!value.trim()) continue;
		const tokens = value.split(/\s+/);
		for (const token of tokens) {
			if (
				!CSP_KEYWORDS.test(token) &&
				!CSP_HASH_OR_NONCE.test(token) &&
				!CSP_SCHEME.test(token) &&
				!CSP_HOST.test(token)
			) {
				errors.push(`${label}: ${directive} has an unrecognised source "${token}"`);
			}
		}
		if (
			directive === "script-src" &&
			tokens.some((token) => token === "'unsafe-eval'" || token === "'unsafe-inline'")
		) {
			warnings.push(
				`${label}: script-src allows 'unsafe-inline'/'unsafe-eval'; required by the prebuilt workbench, keep review explicit`,
			);
		}
		if (
			(directive === "connect-src" || directive === "img-src") &&
			tokens.includes("https:")
		) {
			warnings.push(`${label}: ${directive} allows every https: host`);
		}
	}
	return { errors, warnings };
}

/**
 * Parse the static extension -> media-type table from Hosted::MIME.
 */
export function parseMimeRows(source) {
	const match = source.match(
		/ROWS\s*:\s*&\[\s*\(\s*&str\s*,\s*&str\s*\)\s*\]\s*=\s*&\[([\s\S]*?)\];/,
	);
	if (!match) throw new Error("Hosted::MIME::FromExtension::ROWS not found");
	return [...match[1].matchAll(/\(\s*"([^"]+)"\s*,\s*"([^"]+)"\s*\)/g)].map(
		(row) => ({ extension: row[1], mediaType: row[2] }),
	);
}

/**
 * Validate the static MIME table: unique, ASCII-sorted, canonical rows.
 */
export function validateMimeRows(rows) {
	const errors = [];
	const seen = new Set();
	for (const { extension, mediaType } of rows) {
		if (!/^[a-z0-9]+$/.test(extension)) {
			errors.push(`MIME extension "${extension}" must be lowercase alphanumeric`);
		}
		if (seen.has(extension)) errors.push(`duplicate MIME extension "${extension}"`);
		seen.add(extension);
		if (
			!/^[a-z0-9][a-z0-9.+-]*\/[a-z0-9][a-z0-9.+-]*(?:;\s*charset=[a-z0-9-]+)?$/.test(
				mediaType,
			)
		) {
			errors.push(`MIME type "${mediaType}" for ".${extension}" is not canonical`);
		}
	}
	const sorted = [...rows].sort((left, right) =>
		left.extension < right.extension ? -1 : left.extension > right.extension ? 1 : 0,
	);
	if (sorted.some((row, index) => row.extension !== rows[index].extension)) {
		errors.push("MIME rows must be sorted by extension so lookups can binary-search");
	}
	return errors;
}

const isLoopbackPattern = (url) => {
	const match = url.match(/^(https?):\/\/([^/:]+)(?::(?:\*|\d+))?(?:\/.*)?$/);
	return Boolean(match) && LOOPBACK_HOSTS.has(match[2]);
};

/**
 * Validate the whole repository. Returns `{ errors, warnings, info }`.
 */
export function validateRepository(repoRoot = REPO_ROOT) {
	const errors = [];
	const warnings = [];
	const info = {};

	const { artifacts, commands, required, descriptor } = renderArtifacts(repoRoot);
	info.registeredCommands = commands.length;
	info.registeredWireNames = new Set(commands.map((command) => command.wire)).size;
	info.requiredWebviewPermissions = [...required.keys()].sort();

	// --- App permission file freshness + ACL completeness ---
	const permissionsText = read(repoRoot, PATHS.permissions);
	if (permissionsText !== artifacts.get(PATHS.permissions)) {
		errors.push(
			`${PATHS.permissions}: stale; run \`node Script/GenerateTauriSurface.mjs\``,
		);
	}
	const parsedPermissions = parsePermissionsToml(permissionsText);
	const allowed = new Set(parsedPermissions.allow);
	const registeredWire = new Set(commands.map((command) => command.wire));
	for (const wire of registeredWire) {
		if (!allowed.has(wire)) {
			errors.push(
				`${PATHS.permissions}: registered command "${wire}" is missing from commands.allow (Tauri ACL will reject it)`,
			);
		}
	}
	for (const wire of allowed) {
		if (!registeredWire.has(wire)) {
			errors.push(
				`${PATHS.permissions}: allowed command "${wire}" is not registered by generate_handler!`,
			);
		}
	}
	const allowCounts = new Map();
	for (const wire of parsedPermissions.allow) {
		allowCounts.set(wire, (allowCounts.get(wire) ?? 0) + 1);
	}
	for (const [wire, count] of allowCounts) {
		if (count > 1) errors.push(`${PATHS.permissions}: duplicate commands.allow entry "${wire}"`);
	}
	for (const aggregate of parsedPermissions.aggregatePermissions) {
		if (!parsedPermissions.identifiers.includes(aggregate)) {
			errors.push(
				`${PATHS.permissions}: [default] references unknown permission "${aggregate}"`,
			);
		}
	}

	// --- Capabilities: freshness, validity, minimality ---
	const catalog = loadPermissionCatalog(repoRoot);
	for (const [name, policy] of Object.entries(descriptor.capabilities ?? {})) {
		const relativePath = `${PATHS.capabilitiesDir}/${name}.json`;
		const absolutePath = join(repoRoot, relativePath);
		if (!existsSync(absolutePath)) {
			errors.push(`${relativePath}: missing; run \`node Script/GenerateTauriSurface.mjs\``);
			continue;
		}
		const actualText = readFileSync(absolutePath, "utf8");
		let actual;
		try {
			actual = JSON.parse(actualText);
		} catch (cause) {
			errors.push(`${relativePath}: invalid JSON (${cause.message})`);
			continue;
		}
		const generated = JSON.parse(artifacts.get(relativePath));
		if (!isDeepStrictEqual(actual, generated)) {
			errors.push(
				`${relativePath}: stale; run \`node Script/GenerateTauriSurface.mjs\``,
			);
		}
		if (actual.identifier !== name) {
			errors.push(`${relativePath}: identifier "${actual.identifier}" must equal "${name}"`);
		}
		if (!Array.isArray(actual.windows) || actual.windows.length === 0) {
			errors.push(`${relativePath}: windows must be a non-empty array`);
		}
		if (!Array.isArray(actual.permissions)) {
			errors.push(`${relativePath}: permissions must be an array`);
			continue;
		}
		const validation = validateCapabilityPermissions(actual.permissions, catalog);
		errors.push(...validation.errors.map((message) => `${relativePath}: ${message}`));
		for (const { permission, aggregate } of validation.redundant) {
			errors.push(
				`${relativePath}: "${permission}" is already implied by "${aggregate}"; remove the redundant grant`,
			);
		}
		const appPermissions = new Set(policy.appPermissions ?? []);
		const granted = new Set(actual.permissions);
		for (const permission of required.keys()) {
			if (!granted.has(permission)) {
				errors.push(
					`${relativePath}: missing "${permission}" required by ${[...required.get(permission)][0]}`,
				);
			}
		}
		for (const permission of granted) {
			if (required.has(permission) || appPermissions.has(permission)) continue;
			errors.push(
				`${relativePath}: unused permission "${permission}" (not required by webview sources or appPermissions)`,
			);
		}
		for (const url of actual.remote?.urls ?? []) {
			if (!isLoopbackPattern(url)) {
				errors.push(`${relativePath}: remote URL "${url}" is not a loopback http(s) pattern`);
			}
		}
	}
	if (!descriptor.capabilities || Object.keys(descriptor.capabilities).length === 0) {
		errors.push(`${PATHS.descriptor}: no capabilities declared`);
	}

	// --- Generated typed Rust table freshness ---
	for (const [relativePath, expected] of artifacts) {
		if (
			relativePath === PATHS.permissions ||
			relativePath.startsWith(`${PATHS.capabilitiesDir}/`)
		) {
			continue;
		}
		const absolutePath = join(repoRoot, relativePath);
		if (!existsSync(absolutePath)) {
			errors.push(`${relativePath}: missing; run \`node Script/GenerateTauriSurface.mjs\``);
		} else if (readFileSync(absolutePath, "utf8") !== expected) {
			errors.push(
				`${relativePath}: stale; run \`node Script/GenerateTauriSurface.mjs\``,
			);
		}
	}

	// --- CSP across the Tauri config profiles ---
	let baseCsp = null;
	const baseConfig = JSON.parse(read(repoRoot, PATHS.tauriConfigs.base));
	baseCsp = baseConfig.app?.security?.csp ?? null;
	if (!baseCsp) {
		errors.push(`${PATHS.tauriConfigs.base}: app.security.csp is missing`);
	} else {
		const checked = validateCsp(baseCsp, PATHS.tauriConfigs.base);
		errors.push(...checked.errors);
		warnings.push(...checked.warnings);
		const devCsp = baseConfig.app?.security?.devCsp;
		if (devCsp !== undefined) {
			if (isDeepStrictEqual(devCsp, baseCsp)) {
				warnings.push(
					`${PATHS.tauriConfigs.base}: devCsp duplicates csp exactly; remove devCsp and let dev fall back to csp`,
				);
			} else {
				const devChecked = validateCsp(devCsp, `${PATHS.tauriConfigs.base} devCsp`);
				errors.push(...devChecked.errors);
				warnings.push(...devChecked.warnings);
			}
		}
		if (baseConfig.app?.security?.assetProtocol?.enable === true) {
			warnings.push(`${PATHS.tauriConfigs.base}: assetProtocol is enabled; confirm its scope is minimal`);
		}
		if (baseConfig.app?.security?.dangerousDisableAssetCspModification === true) {
			warnings.push(
				`${PATHS.tauriConfigs.base}: dangerousDisableAssetCspModification disables Tauri's CSP nonce/hash injection; CSP is static and must stay reviewed`,
			);
		}
		// Optional cross-check against Rest's reflected tauriConfig fact. The
		// generator deliberately reads the canonical config, not the fact; a
		// stale fact is reported so consumers of the fact do not drift.
		const factRelativePath = "Element/Rest/Generated/Fact/tauriConfig.json";
		if (existsSync(join(repoRoot, factRelativePath))) {
			try {
				const rows = JSON.parse(read(repoRoot, factRelativePath));
				if (Array.isArray(rows)) {
					const byKey = new Map(rows.map((row) => [row.Key, row.Value]));
					for (const [directive, rawValue] of Object.entries(baseCsp)) {
						const expectedValue = Array.isArray(rawValue)
							? rawValue.join(" ")
							: rawValue;
						const factKey = `app.security.csp.${directive}`;
						if (byKey.get(factKey) !== expectedValue) {
							warnings.push(
								`${factRelativePath}: CSP fact "${factKey}" disagrees with ${PATHS.tauriConfigs.base}; refresh the Rest tauriConfig fact`,
							);
						}
					}
					const hasDevCspRows = rows.some((row) =>
						String(row.Key).startsWith("app.security.devCsp"),
					);
					if (hasDevCspRows && baseConfig.app?.security?.devCsp === undefined) {
						warnings.push(
							`${factRelativePath}: fact still carries app.security.devCsp rows after devCsp was removed from ${PATHS.tauriConfigs.base}; refresh the Rest tauriConfig fact`,
						);
					}
					info.tauriConfigFactRows = rows.length;
				}
			} catch (cause) {
				warnings.push(
					`${factRelativePath}: cannot cross-check CSP fact (${cause.message})`,
				);
			}
		}
	}
	for (const key of ["prod", "store"]) {
		const relativePath = PATHS.tauriConfigs[key];
		const absolutePath = join(repoRoot, relativePath);
		if (!existsSync(absolutePath)) continue;
		const config = JSON.parse(readFileSync(absolutePath, "utf8"));
		const csp = config.app?.security?.csp;
		if (csp === undefined) continue;
		const checked = validateCsp(csp, relativePath);
		errors.push(...checked.errors);
		warnings.push(...checked.warnings);
		if (baseCsp && !isDeepStrictEqual(csp, baseCsp)) {
			errors.push(
				`${relativePath}: app.security.csp differs from ${PATHS.tauriConfigs.base}; keep one CSP source of truth`,
			);
		}
	}

	// --- Static MIME table ---
	const mimeRelative = descriptor.mimeTable ?? "Substrate/Hosted/Source/MIME/FromExtension.rs";
	const mimeRows = parseMimeRows(read(repoRoot, mimeRelative));
	errors.push(...validateMimeRows(mimeRows).map((message) => `${mimeRelative}: ${message}`));
	info.mimeRows = mimeRows.length;

	// --- Generated transport manifest presence (owned by Maintain Codegen) ---
	info.transportManifest = existsSync(
		join(repoRoot, "Element/Mountain/Configuration/Generated/Transport/Manifest.rs"),
	);

	return { errors, warnings, info };
}
