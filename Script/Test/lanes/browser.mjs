/**
 * # Script/Test/lanes/browser.mjs: browser/WebView lane seam (not wired yet)
 *
 * The browser lane runs staged modules inside the workbench/WebView host via
 * the existing Sky harness (`Element/Sky/Source/Workbench/TestHarness`,
 * staged as `vs/land-test`) driven through Mountain's DebugREPL `eval`
 * bridge. This module is deliberately a stub: it does not start a browser, a
 * WebView, or a competing harness.
 *
 * A future host adapter should collect one Sky module report per module and
 * pass them to `buildExternalLaneReport` / `adaptWorkbenchModuleReport` from
 * `../lib/external.mjs`, then return `{ exitCode, report }` like the Node lane.
 * Until then the CLI exits with code 3 and writes a report whose `errors`
 * explains what is missing.
 */

import { createReport, finalizeReport } from "../lib/report.mjs";

export const LANE = "browser";

export const HOST_ADAPTER_WIRED = false;

export const WIRING_HINT =
	"browser lane host adapter is not wired yet: no browser/WebView adapter is configured. " +
	"The shared report adapter is Script/Test/lib/external.mjs (adaptWorkbenchModuleReport, buildExternalLaneReport); " +
	"the existing workbench harness is Element/Sky/Source/Workbench/TestHarness (staged as vs/land-test) driven through Mountain DebugREPL. " +
	"This CLI does not start a competing browser harness.";

/**
 * @param {{ variant?: string | null, modules?: string[], grep?: string | null, packageIdentity?: { name: string, version: string | null } | null }} [options]
 * @returns {{ exitCode: number, report: Record<string, any> }}
 */
export function runBrowserLane(options = {}) {
	const {
		variant = null,
		modules = [],
		grep = null,
		packageIdentity = null,
	} = options;
	const report = createReport({
		lane: LANE,
		variant,
		packageIdentity,
		nodeVersion: process.version,
		selection: {
			modules: modules.length > 0 ? [...modules] : null,
			grep: grep ?? null,
		},
	});

	report.errors.push(WIRING_HINT);
	finalizeReport(report);

	return { exitCode: 3, report };
}
