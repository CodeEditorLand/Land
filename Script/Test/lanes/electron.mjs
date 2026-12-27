/**
 * # Script/Test/lanes/electron.mjs: Electron-oracle lane seam (not wired yet)
 *
 * The Electron-oracle lane runs staged modules in the packaged/real Electron
 * (or packaged Land oracle) host and records results in the shared
 * `land.test.report.v1` shape. The opt-in oracle driver itself lives at
 * `Element/Rest/Test/Upstream/ElectronOracle.mjs` (gate `LAND_ELECTRON_ORACLE`, commands
 * check/install/stage/run/diff, its own `land.electron-oracle.*` schemas).
 * This module is only the shared-report seam: it is a stub and launches no
 * Electron process.
 *
 * A future oracle adapter should collect one host report per module and call
 * `buildExternalLaneReport` / `adaptWorkbenchModuleReport` from
 * `../lib/external.mjs`, then return `{ exitCode, report }` like the Node lane.
 * Until then the CLI exits with code 3 and writes a report whose `errors`
 * explains what is missing.
 */

import { createReport, finalizeReport } from "../lib/report.mjs";

export const LANE = "electron";

export const HOST_ADAPTER_WIRED = false;

export const WIRING_HINT =
	"electron-oracle lane host adapter is not wired yet: no Electron/oracle adapter is configured. " +
	"The shared report adapter is Script/Test/lib/external.mjs (adaptWorkbenchModuleReport, buildExternalLaneReport); " +
	"the opt-in oracle driver is Element/Rest/Test/Upstream/ElectronOracle.mjs (gate LAND_ELECTRON_ORACLE); " +
	"an adapter should feed its per-module results into the shared report. This CLI does not launch Electron.";

/**
 * @param {{ variant?: string | null, modules?: string[], grep?: string | null, packageIdentity?: { name: string, version: string | null } | null }} [options]
 * @returns {{ exitCode: number, report: Record<string, any> }}
 */
export function runElectronLane(options = {}) {
	const {
		variant = null,
		modules = [],
		grep = null,
		packageIdentity = null,
	} = options;
	const report = createReport({
		lane: LANE,
		nodeVersion: process.version,
		packageIdentity,
		selection: {
			grep: grep ?? null,
			modules: modules.length > 0 ? [...modules] : null,
		},
		variant,
	});

	report.errors.push(WIRING_HINT);
	finalizeReport(report);

	return { exitCode: 3, report };
}
