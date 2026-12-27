#!/usr/bin/env node
/**
 * Read-only validator for Mountain's generated Tauri security surface.
 *
 *   node Script/VerifyTauriSurface.mjs
 *
 * Checks:
 * - permissions/default.toml is fresh and its commands.allow matches every
 *   registered handler's Tauri wire name (honouring `rename = "..."`), with no
 *   missing, stale or duplicate entries;
 * - capabilities/*.json are fresh, every referenced permission exists in the
 *   vendored Tauri permission references, no grant is redundant with a
 *   `default` aggregate, and the permission set equals what authored webview
 *   sources actually use (no unused grants);
 * - capability remote URL patterns are loopback-only;
 * - app.security.csp is well-formed, devCsp is not a duplicate, and the
 *   release/profile configs that carry CSP agree with the base config;
 * - Hosted::MIME::FromExtension::ROWS is unique, sorted and canonical.
 *
 * Writes nothing; exits 1 on any error. Warnings are review notes.
 */
import { validateRepository } from "./TauriSurface.mjs";

const { errors, warnings, info } = validateRepository();

console.log("Tauri surface validation");
console.log(`  registered commands: ${info.registeredCommands} (${info.registeredWireNames} unique wire names)`);
console.log(`  required webview permissions: ${info.requiredWebviewPermissions.join(", ") || "(none)"}`);
console.log(`  static MIME rows: ${info.mimeRows}`);

for (const warning of warnings) console.log(`warning: ${warning}`);
for (const error of errors) console.error(`error: ${error}`);

if (errors.length > 0) {
	console.error(`FAILED: ${errors.length} error(s)`);
	process.exitCode = 1;
} else {
	console.log("OK");
}
