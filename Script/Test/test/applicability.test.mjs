/**
 * # Script/Test/test/applicability.test.mjs: self-tests for the declarative
 * post-run applicability overlay.
 *
 * Synthetic module records cover the classification contract (matching,
 * preserving unknown failures and passes, conditions, unmatched rules, totals
 * patch, malformed profiles). Report-backed tests validate `land.json` against
 * the authoritative stable-full2 / focused reports when those artifacts are
 * present in `Target/tmp/land-test`.
 */

import assert from "node:assert/strict";
import crypto from "node:crypto";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { test } from "node:test";

import {
	APPLICABILITY_SCHEMA,
	applicabilityProfilePath,
	applyApplicability,
	defaultFixtureDigest,
	DEV_CONTAINER_CLI_VERSION,
	loadApplicabilityProfile,
	mergeTotalsPatch,
	normalizeApplicabilityRules,
	probeDevContainerCLI,
	summarizeApplicabilityProfile,
	validateApplicabilityProfile,
} from "../lib/applicability.mjs";
import { createReport, finalizeReport } from "../lib/report.mjs";
import { REPO_ROOT } from "./helpers/fixture.mjs";

const REPORT_DIR = path.join(REPO_ROOT, "Target", "tmp", "land-test");
const FULL2_PATH = path.join(REPORT_DIR, "stable-full2.json");
const FOCUSED_PATH = path.join(REPORT_DIR, "after-runtime-focused.json");
const JSCHARDET_PATH = path.join(REPORT_DIR, "after-jschardet-focused.json");

const FIXTURE_REL =
	"vs/workbench/services/textfile/test/node/encoding/fixtures/some_utf8.css";
const FIXTURE_SHA256 =
	"896241a4368d367c9d3cfafb1eb8ab974062fbb76e5352d7a3e45a806da029de";

const MODULE = Object.freeze({
	agentHostTelemetry:
		"vs/platform/agentHost/test/node/agentHostTelemetryService.test",
	codex: "vs/platform/agentHost/test/node/codex/codexSkuTelemetry.test",
	copilot: "vs/platform/agentHost/test/node/copilotAgent.test",
	devContainer:
		"vs/platform/agentHost/test/node/devContainerAgentHostService.test",
	encoding: "vs/workbench/services/textfile/test/node/encoding/encoding.test",
	gallery:
		"vs/platform/extensionManagement/test/common/extensionGalleryService.test",
	missionControl: "vs/platform/agentHost/test/node/missionControlHost.test",
	ssh: "vs/platform/agentHost/test/node/sshRemoteAgentHostService.test",
});

const EXCLUDED_MODULES = Object.freeze([
	"vs/platform/request/test/node/requestService.test",
	"vs/platform/agentHost/test/node/protocolServerHandler.test",
	"vs/platform/agentHost/test/node/agentService.test",
	"vs/platform/agentHost/test/node/missionControlProtocolServer.test",
]);

function missingReport(file) {
	return fs.existsSync(file)
		? false
		: `${path.relative(REPO_ROOT, file)} is not present`;
}

function loadReport(file) {
	return JSON.parse(fs.readFileSync(file, "utf8"));
}

function moduleRecord(overrides = {}) {
	return {
		kind: "test",
		layer: "node",
		module: "vs/test/sample.test",
		state: "failed",
		passed: 0,
		failed: 0,
		pending: 0,
		durationMs: 1,
		failures: [],
		...overrides,
	};
}

function testFailure(title, message = `assertion failed: ${title}`) {
	return { message, title, type: "test" };
}

function syntheticRule(overrides = {}) {
	return {
		id: "synthetic-rule",
		module: "vs/test/sample.test",
		class: "intentional-variant",
		reason: "synthetic reason: upstream assertion does not apply",
		evidence: "synthetic evidence",
		titles: ["declared one", "declared two"],
		...overrides,
	};
}

function moduleByID(modules, moduleID) {
	const found = modules.find((record) => record.module === moduleID);

	assert.ok(found, `module ${moduleID} not found in report`);

	return found;
}

function makeReport(modules) {
	const report = createReport({
		lane: "node",
		nodeVersion: process.version,
		variant: "Full",
	});

	report.modules = modules;

	return report;
}

/** The integration sequence documented for node-lane. */
function finalizeWithOverlay(report, context) {
	const overlay = applyApplicability(report.modules, context);

	report.modules = overlay.modules;
	report.warnings.push(...overlay.warnings);
	finalizeReport(report);
	report.totals = mergeTotalsPatch(report.totals, overlay.totalsPatch);

	return overlay;
}

test("land.json declares the audited rules with exact per-module counts", () => {
	const profile = loadApplicabilityProfile();

	assert.equal(profile.schema, APPLICABILITY_SCHEMA);
	assert.equal(profile.profile, "land");
	assert.equal(
		applicabilityProfilePath(),
		path.join(
			REPO_ROOT,
			"Element",
			"Rest",
			"Test",
			"Upstream",
			"Applicability",
			"land.json",
		),
	);

	const summary = summarizeApplicabilityProfile(profile);

	assert.equal(summary.rules, 8);
	assert.equal(summary.exactTitles, 85);
	assert.equal(summary.titlePatterns, 1);
	assert.equal(summary.modules.length, 8);

	const byModule = new Map(
		summary.modules.map((entry) => [entry.module, entry]),
	);
	const expected = [
		[MODULE.gallery, "intentional-variant", 51, 0],
		[MODULE.codex, "intentional-variant", 23, 0],
		[MODULE.copilot, "intentional-variant", 2, 0],
		[MODULE.agentHostTelemetry, "intentional-variant", 1, 0],
		[MODULE.missionControl, "intentional-branding", 2, 0],
		[MODULE.ssh, "intentional-branding", 1, 0],
		[MODULE.devContainer, "environment-prerequisite", 4, 1],
		[MODULE.encoding, "known-upstream-defect", 1, 0],
	];

	for (const [moduleID, klass, exactTitles, titlePatterns] of expected) {
		const entry = byModule.get(moduleID);

		assert.ok(entry, `missing rule summary for ${moduleID}`);
		assert.equal(entry.rules, 1, moduleID);
		assert.deepEqual(entry.classes, [klass], moduleID);
		assert.equal(entry.exactTitles, exactTitles, moduleID);
		assert.equal(entry.titlePatterns, titlePatterns, moduleID);
	}

	for (const excluded of EXCLUDED_MODULES) {
		assert.equal(
			byModule.has(excluded),
			false,
			`must not carry a rule: ${excluded}`,
		);
	}

	const rules = normalizeApplicabilityRules(profile);
	const byID = new Map(rules.map((rule) => [rule.id, rule]));

	for (const rule of rules) {
		assert.ok(rule.reason.trim().length > 0, `${rule.id} reason`);
		assert.ok(rule.evidence.trim().length > 0, `${rule.id} evidence`);
	}

	assert.match(
		byID.get("gallery-transport-mountain-ipc").reason,
		/^gallery\.transport=mountain-ipc/,
	);
	for (const id of [
		"telemetry-codex-sku-appender-capture",
		"telemetry-copilot-sku-appender-capture",
		"telemetry-collector-appender-timeout",
	]) {
		assert.match(
			byID.get(id).reason,
			/^telemetry\.transport=mountain-ipc/,
			id,
		);
	}

	assert.deepEqual(
		byID.get("brand-mission-control-host-application-names").requires,
		{
			brandProfile: ["land-branded"],
		},
	);
	assert.deepEqual(byID.get("brand-ssh-remote-cli-data-folder").requires, {
		brandProfile: ["land-branded"],
	});
	assert.deepEqual(byID.get("devcontainer-cli-unavailable").requires, {
		capabilities: { devContainerCli: false },
	});
	assert.deepEqual(
		byID.get("encoding-detectbom-utf8-upstream-fixture").requires,
		{
			fixture: { path: FIXTURE_REL, sha256: FIXTURE_SHA256 },
		},
	);
	assert.deepEqual(
		byID.get("devcontainer-cli-unavailable").patterns.map((p) => p.source),
		[
			"^Dev Container Agent Host Main Service uses an unregistered Docker executable setting \\(.+\\) and refreshes discovery after changes$",
		],
	);
});

test(
	"land.json validates cleanly against stable-full2.json",
	{ skip: missingReport(FULL2_PATH) },
	() => {
		const report = loadReport(FULL2_PATH);
		const validation = validateApplicabilityProfile(
			loadApplicabilityProfile(),
			report.modules,
		);

		assert.deepEqual(validation.issues, []);
		assert.equal(validation.ok, true);
		assert.equal(validation.counts.rules, 8);
		assert.equal(validation.counts.exactTitles, 85);
		assert.equal(validation.counts.titlePatterns, 1);
		assert.equal(validation.counts.matchedTests, 87);

		const expectedMatched = new Map([
			[MODULE.gallery, 51],
			[MODULE.codex, 23],
			[MODULE.copilot, 2],
			[MODULE.agentHostTelemetry, 1],
			[MODULE.missionControl, 2],
			[MODULE.ssh, 1],
			[MODULE.devContainer, 6],
			[MODULE.encoding, 1],
		]);

		for (const entry of validation.counts.byModule) {
			assert.equal(entry.missing, 0, entry.module);
			assert.equal(
				entry.matchedTests,
				expectedMatched.get(entry.module),
				entry.module,
			);
			// Every claimed test is a recorded failure of that module.
			const record = moduleByID(report.modules, entry.module);
			assert.ok(entry.matchedTests <= record.failed, entry.module);
		}

		assert.equal(validation.counts.matchedTests, 87);
	},
);

test(
	"land.json validates cleanly against focused reports with partial: true",
	{ skip: missingReport(FOCUSED_PATH) || missingReport(JSCHARDET_PATH) },
	() => {
		const profile = loadApplicabilityProfile();

		const focused = loadReport(FOCUSED_PATH);
		const focusedValidation = validateApplicabilityProfile(
			profile,
			focused.modules,
			{ partial: true },
		);

		assert.equal(focusedValidation.ok, true);
		assert.deepEqual(focusedValidation.issues, []);
		assert.equal(focusedValidation.counts.matchedTests, 52);
		assert.equal(
			focusedValidation.counts.byModule.find(
				(entry) => entry.module === MODULE.gallery,
			).matchedTests,
			51,
		);
		assert.equal(
			focusedValidation.counts.byModule.find(
				(entry) => entry.module === MODULE.encoding,
			).matchedTests,
			1,
		);

		// Without partial, absent rule modules are reported rather than ignored.
		const strictFocused = validateApplicabilityProfile(
			profile,
			focused.modules,
		);

		assert.equal(strictFocused.ok, false);
		assert.ok(
			strictFocused.issues.some(
				(issue) =>
					issue.kind === "missing-module" &&
					issue.module === MODULE.codex,
			),
		);

		const jschardet = loadReport(JSCHARDET_PATH);
		const jschardetValidation = validateApplicabilityProfile(
			profile,
			jschardet.modules,
			{ partial: true },
		);

		assert.equal(jschardetValidation.ok, true);
		assert.deepEqual(jschardetValidation.issues, []);
		assert.equal(jschardetValidation.counts.matchedTests, 1);
		assert.equal(
			jschardetValidation.counts.byModule.find(
				(entry) => entry.module === MODULE.encoding,
			).matchedTests,
			1,
		);
	},
);

test(
	"validateApplicabilityProfile flags a typo'd title or pattern instead of failing silently",
	{ skip: missingReport(FULL2_PATH) },
	() => {
		const report = loadReport(FULL2_PATH);
		const profile = loadApplicabilityProfile();
		const typoProfile = structuredClone(profile);
		const galleryRule = typoProfile.rules.find(
			(rule) => rule.id === "gallery-transport-mountain-ipc",
		);
		const originalTitle = galleryRule.titles[0];

		galleryRule.titles[0] = `${originalTitle} (typo)`;

		const validation = validateApplicabilityProfile(
			typoProfile,
			report.modules,
		);

		assert.equal(validation.ok, false);
		assert.equal(validation.issues.length, 1);
		assert.equal(validation.issues[0].kind, "missing-title");
		assert.equal(
			validation.issues[0].ruleID,
			"gallery-transport-mountain-ipc",
		);
		assert.equal(validation.issues[0].title, `${originalTitle} (typo)`);
		assert.equal(validation.counts.matchedTests, 86);

		// The typo is inert at runtime: it warns and leaves the real failure alone.
		const overlay = applyApplicability(report.modules, {
			outDir: report.target?.out,
			profile: typoProfile,
			repoRoot: REPO_ROOT,
			variant: report.variant,
		});
		const gallery = moduleByID(overlay.modules, MODULE.gallery);

		assert.equal(overlay.matched.length, 86);
		assert.equal(gallery.state, "failed");
		assert.equal(gallery.passed, 42);
		assert.equal(gallery.failed, 1);
		assert.equal(gallery.failures.length, 1);
		assert.equal(gallery.failures[0].title, originalTitle);
		assert.equal(gallery.notApplicableTests, 50);
		assert.equal(overlay.warnings.length, 1);
		assert.match(overlay.warnings[0], /gallery-transport-mountain-ipc/);
		assert.match(
			overlay.warnings[0],
			/1 of 51 declared title\(s\)\/pattern\(s\) matched no failed test/,
		);
		assert.match(overlay.warnings[0], /mask nothing/);

		// A regex that matches nothing is reported the same way.
		const patternProfile = structuredClone(profile);
		const devRule = patternProfile.rules.find(
			(rule) => rule.id === "devcontainer-cli-unavailable",
		);

		devRule.titlePatterns = ["^no such dev container title$"];

		const patternValidation = validateApplicabilityProfile(
			patternProfile,
			report.modules,
		);

		assert.equal(patternValidation.ok, false);
		assert.ok(
			patternValidation.issues.some(
				(issue) =>
					issue.kind === "unmatched-pattern" &&
					issue.ruleID === "devcontainer-cli-unavailable",
			),
		);

		// Two rules claiming the same failed test is an overlap issue.
		const overlapProfile = structuredClone(profile);

		overlapProfile.rules.push({
			class: "intentional-variant",
			evidence: "overlap probe",
			id: "duplicate-gallery-claim",
			module: MODULE.gallery,
			reason: "overlap probe",
			titles: [originalTitle],
		});

		const overlapValidation = validateApplicabilityProfile(
			overlapProfile,
			report.modules,
		);

		assert.equal(overlapValidation.ok, false);
		assert.ok(
			overlapValidation.issues.some(
				(issue) =>
					issue.kind === "overlap" &&
					issue.ruleID === "duplicate-gallery-claim",
			),
		);
	},
);

test(
	"stable-full2: declared failures become not_applicable, passes and unknown failures are preserved",
	{ skip: missingReport(FULL2_PATH) },
	() => {
		const report = loadReport(FULL2_PATH);
		const originalModules = structuredClone(report.modules);
		const overlay = applyApplicability(report.modules, {
			outDir: report.target?.out,
			repoRoot: REPO_ROOT,
			variant: report.variant,
		});

		assert.equal(overlay.matched.length, 87);
		assert.deepEqual(overlay.warnings, []);

		const gallery = moduleByID(overlay.modules, MODULE.gallery);

		assert.equal(gallery.state, "passed");
		assert.equal(gallery.passed, 42);
		assert.equal(gallery.failed, 0);
		assert.equal(gallery.pending, 0);
		assert.deepEqual(gallery.failures, []);
		assert.equal(gallery.notApplicableTests, 51);
		assert.equal(gallery.notApplicableFailures.length, 51);
		assert.equal(gallery.notApplicableFailures[0].type, "test");
		assert.equal(
			gallery.notApplicableFailures[0].applicability,
			"not_applicable",
		);
		assert.equal(
			gallery.notApplicableFailures[0].ruleID,
			"gallery-transport-mountain-ipc",
		);
		assert.equal(
			gallery.notApplicableFailures[0].class,
			"intentional-variant",
		);
		assert.match(
			gallery.notApplicableFailures[0].reason,
			/^gallery\.transport=mountain-ipc/,
		);
		assert.ok(gallery.notApplicableFailures[0].evidence.length > 0);
		assert.equal(typeof gallery.notApplicableFailures[0].message, "string");
		assert.deepEqual(
			gallery.notApplicableFailures
				.map((failure) => failure.title)
				.sort(),
			originalModules
				.find((record) => record.module === MODULE.gallery)
				.failures.map((failure) => failure.title)
				.sort(),
		);

		const expected = new Map([
			[
				MODULE.codex,
				{
					klass: "intentional-variant",
					passed: 1,
					pending: 0,
					skipped: 23,
				},
			],
			[
				MODULE.copilot,
				{
					klass: "intentional-variant",
					passed: 1249,
					pending: 0,
					skipped: 2,
				},
			],
			[
				MODULE.agentHostTelemetry,
				{
					klass: "intentional-variant",
					passed: 12,
					pending: 0,
					skipped: 1,
				},
			],
			[
				MODULE.missionControl,
				{
					klass: "intentional-branding",
					passed: 43,
					pending: 0,
					skipped: 2,
				},
			],
			[
				MODULE.ssh,
				{
					klass: "intentional-branding",
					passed: 117,
					pending: 1,
					skipped: 1,
				},
			],
			[
				MODULE.devContainer,
				{
					klass: "environment-prerequisite",
					passed: 106,
					pending: 5,
					skipped: 6,
				},
			],
		]);

		for (const [moduleID, want] of expected) {
			const record = moduleByID(overlay.modules, moduleID);

			assert.equal(record.state, "passed", moduleID);
			assert.equal(record.passed, want.passed, moduleID);
			assert.equal(record.pending, want.pending, moduleID);
			assert.equal(record.failed, 0, moduleID);
			assert.deepEqual(record.failures, [], moduleID);
			assert.equal(record.notApplicableTests, want.skipped, moduleID);
			assert.equal(
				record.notApplicableFailures.length,
				want.skipped,
				moduleID,
			);
			assert.ok(
				record.notApplicableFailures.every(
					(failure) =>
						failure.class === want.klass &&
						failure.applicability === "not_applicable" &&
						failure.reason.length > 0 &&
						failure.evidence.length > 0,
				),
				moduleID,
			);
		}

		const codex = moduleByID(overlay.modules, MODULE.codex);

		assert.match(
			codex.notApplicableFailures[0].reason,
			/^telemetry\.transport=mountain-ipc/,
		);

		// encoding keeps the 9 jschardet/GB failures from full2 untouched and
		// only classifies the known upstream detectBOM fixture defect.
		const encoding = moduleByID(overlay.modules, MODULE.encoding);
		const encodingOriginal = originalModules.find(
			(record) => record.module === MODULE.encoding,
		);

		assert.equal(encoding.state, "failed");
		assert.equal(encoding.passed, 52);
		assert.equal(encoding.failed, 9);
		assert.equal(encoding.failures.length, 9);
		assert.equal(encoding.notApplicableTests, 1);
		assert.equal(encoding.notApplicableFailures.length, 1);
		assert.equal(
			encoding.notApplicableFailures[0].title,
			"Encoding detectBOM UTF-8",
		);
		assert.equal(
			encoding.notApplicableFailures[0].class,
			"known-upstream-defect",
		);
		assert.equal(
			encoding.notApplicableFailures[0].ruleID,
			"encoding-detectbom-utf8-upstream-fixture",
		);
		assert.ok(
			encoding.notApplicableFailures[0].evidence.includes(FIXTURE_SHA256),
		);
		assert.ok(
			!encoding.failures.some(
				(failure) => failure.title === "Encoding detectBOM UTF-8",
			),
		);
		assert.ok(
			encoding.failures.some(
				(failure) =>
					failure.title === "Encoding autoGuessEncoding (ShiftJIS)",
			),
		);
		assert.deepEqual(
			encoding.failures.map((failure) => failure.title).sort(),
			encodingOriginal.failures
				.filter(
					(failure) => failure.title !== "Encoding detectBOM UTF-8",
				)
				.map((failure) => failure.title)
				.sort(),
		);

		// Excluded modules (real bugs, runner cwd, timeouts/flakes, agentService)
		// are untouched by reference, including their failures and states.
		for (const moduleID of EXCLUDED_MODULES) {
			const original = report.modules.find(
				(record) => record.module === moduleID,
			);
			const before = originalModules.find(
				(record) => record.module === moduleID,
			);
			const after = moduleByID(overlay.modules, moduleID);

			assert.ok(original, moduleID);
			assert.ok(before, moduleID);
			// Same object as the input (untouched), and deep-equal to the
			// pre-classification clone.
			assert.strictEqual(after, original, moduleID);
			assert.deepEqual(after, before, moduleID);
			assert.equal(after.notApplicableTests, undefined, moduleID);
			assert.equal(after.notApplicableFailures, undefined, moduleID);
		}

		assert.equal(
			moduleByID(overlay.modules, EXCLUDED_MODULES[0]).failed,
			2,
		);
		assert.equal(
			moduleByID(overlay.modules, EXCLUDED_MODULES[1]).failed,
			5,
		);
		assert.equal(
			moduleByID(overlay.modules, EXCLUDED_MODULES[2]).failed,
			10,
		);
		assert.equal(
			moduleByID(overlay.modules, EXCLUDED_MODULES[3]).failed,
			1,
		);

		assert.deepEqual(overlay.totalsPatch, {
			failed: 39,
			failedModules: 10,
			notApplicableTests: 87,
			passedModules: 1295,
		});

		// The documented finalize sequence produces the same totals and keeps
		// unrelated report errors/ok untouched.
		const finalReport = loadReport(FULL2_PATH);
		const finalOverlay = finalizeWithOverlay(finalReport, {
			outDir: finalReport.target?.out,
			repoRoot: REPO_ROOT,
			variant: finalReport.variant,
		});

		assert.equal(finalOverlay.matched.length, 87);
		assert.equal(finalReport.totals.failed, 39);
		assert.equal(finalReport.totals.failedModules, 10);
		assert.equal(finalReport.totals.passed, 35001);
		assert.equal(finalReport.totals.passedModules, 1295);
		assert.equal(finalReport.totals.pending, 247);
		assert.equal(finalReport.totals.pendingModules, 1);
		assert.equal(finalReport.totals.notApplicable, 2116);
		assert.equal(finalReport.totals.notApplicableTests, 87);
		assert.equal(finalReport.totals.modules, 3430);
		assert.equal(finalReport.errors.length, 638);
		assert.equal(finalReport.ok, false);
	},
);

test(
	"focused reports: gallery passes, encoding recovers only when its other failures are gone",
	{ skip: missingReport(FOCUSED_PATH) || missingReport(JSCHARDET_PATH) },
	() => {
		const focused = loadReport(FOCUSED_PATH);
		const focusedOverlay = applyApplicability(focused.modules, {
			outDir: focused.target?.out,
			repoRoot: REPO_ROOT,
			variant: focused.variant,
		});

		assert.equal(focusedOverlay.matched.length, 52);
		assert.deepEqual(focusedOverlay.warnings, []);

		const gallery = moduleByID(focusedOverlay.modules, MODULE.gallery);
		const encoding = moduleByID(focusedOverlay.modules, MODULE.encoding);

		assert.equal(gallery.state, "passed");
		assert.equal(gallery.passed, 42);
		assert.equal(gallery.failed, 0);
		assert.equal(gallery.notApplicableTests, 51);
		assert.equal(encoding.state, "failed");
		assert.equal(encoding.passed, 54);
		assert.equal(encoding.failed, 16);
		assert.equal(encoding.failures.length, 16);
		assert.equal(encoding.notApplicableTests, 1);
		assert.ok(
			!encoding.failures.some(
				(failure) => failure.title === "Encoding detectBOM UTF-8",
			),
		);
		assert.ok(
			encoding.failures.some((failure) =>
				failure.title.includes("Encoding autoGuessEncoding (ShiftJIS)"),
			),
		);
		assert.deepEqual(focusedOverlay.totalsPatch, {
			failed: 16,
			failedModules: 1,
			notApplicableTests: 52,
			passedModules: 6,
		});

		// The tunnel load error and host-inapplicable perf module stay untouched.
		assert.strictEqual(
			moduleByID(
				focusedOverlay.modules,
				"vs/platform/agentHost/test/node/tunnelAgentHostService.test",
			),
			focused.modules.find(
				(record) =>
					record.module ===
					"vs/platform/agentHost/test/node/tunnelAgentHostService.test",
			),
		);
		assert.strictEqual(
			moduleByID(
				focusedOverlay.modules,
				"vs/base/test/common/filters.perf.test",
			),
			focused.modules.find(
				(record) =>
					record.module === "vs/base/test/common/filters.perf.test",
			),
		);

		// After the jschardet pin, encoding has only the known fixture failure
		// left: it becomes passed with all 70 passes preserved.
		const jschardet = loadReport(JSCHARDET_PATH);
		const jschardetOverlay = finalizeWithOverlay(jschardet, {
			outDir: jschardet.target?.out,
			repoRoot: REPO_ROOT,
			variant: jschardet.variant,
		});
		const recovered = moduleByID(jschardet.modules, MODULE.encoding);

		assert.equal(jschardetOverlay.matched.length, 1);
		assert.equal(
			jschardetOverlay.matched[0].ruleID,
			"encoding-detectbom-utf8-upstream-fixture",
		);
		assert.deepEqual(jschardetOverlay.warnings, []);
		assert.equal(recovered.state, "passed");
		assert.equal(recovered.passed, 70);
		assert.equal(recovered.failed, 0);
		assert.deepEqual(recovered.failures, []);
		assert.equal(recovered.notApplicableTests, 1);
		assert.equal(recovered.notApplicableFailures.length, 1);
		assert.equal(recovered.reason, undefined);
		assert.deepEqual(jschardetOverlay.totalsPatch, {
			failed: 0,
			failedModules: 0,
			notApplicableTests: 1,
			passedModules: 3,
		});
		assert.equal(jschardet.totals.failed, 0);
		assert.equal(jschardet.totals.failedModules, 0);
		assert.equal(jschardet.totals.passed, 89);
		assert.equal(jschardet.totals.passedModules, 3);
		assert.equal(jschardet.totals.notApplicableTests, 1);
		assert.equal(jschardet.totals.missingModules, 1);
		assert.equal(jschardet.ok, false);
		// The missing colorRegistryExport module is untouched.
		assert.equal(
			moduleByID(
				jschardet.modules,
				"vs/workbench/contrib/colorTheme/common/colorRegistryExport.test",
			).state,
			"missing",
		);

		// A run selecting only gallery becomes ok after finalization.
		const full2 = loadReport(FULL2_PATH);
		const galleryOnly = makeReport([
			structuredClone(moduleByID(full2.modules, MODULE.gallery)),
		]);
		const galleryOverlay = finalizeWithOverlay(galleryOnly, {
			outDir: full2.target?.out,
			repoRoot: REPO_ROOT,
			variant: full2.variant,
		});

		assert.equal(galleryOverlay.matched.length, 51);
		assert.equal(galleryOnly.totals.failed, 0);
		assert.equal(galleryOnly.totals.failedModules, 0);
		assert.equal(galleryOnly.totals.passed, 42);
		assert.equal(galleryOnly.totals.passedModules, 1);
		assert.equal(galleryOnly.totals.notApplicable, 0);
		assert.equal(galleryOnly.totals.notApplicableTests, 51);
		assert.equal(galleryOnly.ok, true);
	},
);

test(
	"real brand, capability and fixture conditions switch their rules off without masking failures",
	{ skip: missingReport(FULL2_PATH) },
	() => {
		const report = loadReport(FULL2_PATH);
		const baseContext = {
			outDir: report.target?.out,
			repoRoot: REPO_ROOT,
			variant: report.variant,
		};

		// Default brand profile is land-branded: all 87 declarations apply.
		const defaults = applyApplicability(report.modules, baseContext);

		assert.equal(defaults.matched.length, 87);

		// Upstream brand profile: only the 3 branding assertions stay failures.
		const upstream = applyApplicability(report.modules, {
			...baseContext,
			brandProfile: "upstream",
		});
		const upstreamMissionControl = moduleByID(
			upstream.modules,
			MODULE.missionControl,
		);
		const upstreamSsh = moduleByID(upstream.modules, MODULE.ssh);

		assert.equal(upstream.matched.length, 84);
		assert.deepEqual(upstream.warnings, []);
		assert.strictEqual(
			upstreamMissionControl,
			report.modules.find(
				(record) => record.module === MODULE.missionControl,
			),
		);
		assert.strictEqual(
			upstreamSsh,
			report.modules.find((record) => record.module === MODULE.ssh),
		);
		assert.equal(upstreamMissionControl.state, "failed");
		assert.equal(upstreamMissionControl.failed, 2);
		assert.equal(upstreamSsh.state, "failed");
		assert.equal(upstreamSsh.failed, 1);
		assert.equal(
			moduleByID(upstream.modules, MODULE.gallery).state,
			"passed",
		);
		assert.deepEqual(upstream.totalsPatch, {
			failed: 42,
			failedModules: 12,
			notApplicableTests: 84,
			passedModules: 1293,
		});

		// LAND_BRAND_PROFILE also selects the brand profile.
		const envUpstream = applyApplicability(report.modules, {
			...baseContext,
			env: { LAND_BRAND_PROFILE: "upstream" },
		});

		assert.equal(envUpstream.matched.length, 84);

		// devContainerCli available: the 6 dev-container assertions stay failures.
		const withCLI = applyApplicability(report.modules, {
			...baseContext,
			capabilities: { devContainerCli: true },
		});
		const devContainer = moduleByID(withCLI.modules, MODULE.devContainer);

		assert.equal(withCLI.matched.length, 81);
		assert.deepEqual(withCLI.warnings, []);
		assert.strictEqual(
			devContainer,
			report.modules.find(
				(record) => record.module === MODULE.devContainer,
			),
		);
		assert.equal(devContainer.state, "failed");
		assert.equal(devContainer.failed, 6);
		assert.equal(devContainer.passed, 106);
		assert.equal(devContainer.pending, 5);
		assert.equal(
			moduleByID(withCLI.modules, MODULE.gallery).state,
			"passed",
		);
		assert.equal(
			moduleByID(withCLI.modules, MODULE.encoding).notApplicableTests,
			1,
		);
		assert.deepEqual(withCLI.totalsPatch, {
			failed: 45,
			failedModules: 11,
			notApplicableTests: 81,
			passedModules: 1294,
		});

		// A different fixture digest: the detectBOM failure stays among encoding's 10.
		const withOtherFixture = applyApplicability(report.modules, {
			...baseContext,
			capabilities: { fixtureDigest: () => "0".repeat(64) },
		});
		const encoding = moduleByID(withOtherFixture.modules, MODULE.encoding);

		assert.equal(withOtherFixture.matched.length, 86);
		assert.deepEqual(withOtherFixture.warnings, []);
		assert.strictEqual(
			encoding,
			report.modules.find((record) => record.module === MODULE.encoding),
		);
		assert.equal(encoding.state, "failed");
		assert.equal(encoding.failed, 10);
		assert.equal(encoding.passed, 52);
		assert.ok(
			encoding.failures.some(
				(failure) => failure.title === "Encoding detectBOM UTF-8",
			),
		);
		assert.deepEqual(withOtherFixture.totalsPatch, {
			failed: 40,
			// devContainer still recovers (its 6 matched failures are gated on
			// devContainerCli, not on the fixture); encoding stays failed, so
			// the original 17 failed modules drop by 7 to 10 and the original
			// 1288 passed modules rise by 7 to 1295.
			failedModules: 10,
			notApplicableTests: 86,
			passedModules: 1295,
		});
	},
);

test("matched failures are removed while unknown failures and passes are preserved", () => {
	const record = moduleRecord({
		failed: 3,
		failures: [
			testFailure("declared one"),
			testFailure("undeclared unknown failure"),
			testFailure("declared two"),
		],
		passed: 5,
	});
	const overlay = applyApplicability([record], { rules: [syntheticRule()] });
	const classified = overlay.modules[0];

	assert.equal(overlay.matched.length, 2);
	assert.deepEqual(
		overlay.matched.map((entry) => entry.title),
		["declared one", "declared two"],
	);
	assert.equal(overlay.matched[0].module, "vs/test/sample.test");
	assert.equal(overlay.matched[0].ruleID, "synthetic-rule");
	assert.equal(overlay.matched[0].class, "intentional-variant");
	assert.equal(
		overlay.matched[0].reason,
		"synthetic reason: upstream assertion does not apply",
	);
	assert.equal(overlay.matched[0].evidence, "synthetic evidence");
	assert.match(overlay.matched[0].message, /declared one/);
	assert.equal(classified.state, "failed");
	assert.equal(classified.passed, 5);
	assert.equal(classified.failed, 1);
	assert.equal(classified.pending, 0);
	assert.deepEqual(classified.failures, [
		testFailure("undeclared unknown failure"),
	]);
	assert.strictEqual(classified.failures[0], record.failures[1]);
	assert.equal(classified.notApplicableTests, 2);
	assert.equal(classified.notApplicableFailures.length, 2);
	assert.equal(
		classified.notApplicableFailures[0].applicability,
		"not_applicable",
	);
	assert.equal(classified.notApplicableFailures[0].ruleID, "synthetic-rule");
	assert.equal(
		classified.notApplicableFailures[0].message,
		"assertion failed: declared one",
	);
	assert.deepEqual(overlay.totalsPatch, { failed: 1, notApplicableTests: 2 });
	assert.deepEqual(overlay.warnings, []);

	// A module with remaining passes becomes passed; passes are never changed.
	const passingRecord = moduleRecord({
		failed: 2,
		failures: [testFailure("declared one"), testFailure("declared two")],
		passed: 7,
	});
	const passingOverlay = applyApplicability([passingRecord], {
		rules: [syntheticRule()],
	});
	const passingModule = passingOverlay.modules[0];

	assert.equal(passingModule.state, "passed");
	assert.equal(passingModule.passed, 7);
	assert.equal(passingModule.failed, 0);
	assert.deepEqual(passingModule.failures, []);
	assert.equal(passingModule.notApplicableTests, 2);
	assert.equal(passingModule.reason, undefined);
	assert.deepEqual(passingOverlay.totalsPatch, {
		failed: 0,
		failedModules: 0,
		notApplicableTests: 2,
		passedModules: 1,
	});

	// A title declared by a rule that only passed is never reclassified: the
	// rule warns and the passing module is returned unchanged.
	const alreadyPassing = moduleRecord({
		failed: 0,
		failures: [],
		module: "vs/test/sample.test",
		passed: 3,
		state: "passed",
	});
	const passingRuleOverlay = applyApplicability([alreadyPassing], {
		rules: [syntheticRule({ titles: ["declared one"] })],
	});

	assert.equal(passingRuleOverlay.matched.length, 0);
	assert.strictEqual(passingRuleOverlay.modules[0], alreadyPassing);
	assert.equal(passingRuleOverlay.modules[0].passed, 3);
	assert.equal(passingRuleOverlay.modules[0].notApplicableTests, undefined);
	assert.deepEqual(passingRuleOverlay.totalsPatch, { notApplicableTests: 0 });
	assert.equal(passingRuleOverlay.warnings.length, 1);
	assert.match(passingRuleOverlay.warnings[0], /module state is "passed"/);
	assert.match(passingRuleOverlay.warnings[0], /mask nothing/);
});

test("only failed tests of type test are eligible; hooks, timeouts and load errors are never masked", () => {
	const record = moduleRecord({
		failed: 3,
		failures: [
			{ message: "hook failed", title: "declared one", type: "hook" },
			testFailure("declared two"),
			{
				message: "watchdog timeout",
				title: "declared one",
				type: "timeout",
			},
		],
		passed: 2,
	});
	const overlay = applyApplicability([record], {
		rules: [syntheticRule()],
	});
	const classified = overlay.modules[0];

	assert.equal(overlay.matched.length, 1);
	assert.equal(overlay.matched[0].title, "declared two");
	assert.equal(classified.state, "failed");
	assert.equal(classified.failed, 2);
	assert.equal(classified.failures.length, 2);
	assert.equal(classified.failures[0].type, "hook");
	assert.equal(classified.failures[1].type, "timeout");
	assert.equal(classified.notApplicableTests, 1);
	// "declared one" only appears as hook/timeout failures, so its declaration
	// is unmatched and warns rather than masking them.
	assert.equal(overlay.warnings.length, 1);
	assert.match(
		overlay.warnings[0],
		/1 of 2 declared title\(s\)\/pattern\(s\) matched no failed test/,
	);

	// Load/missing/error modules without test failures stay untouched.
	for (const state of ["error", "missing", "empty"]) {
		const untouched = moduleRecord({
			failed: 0,
			failures: [
				{ message: "cannot load", title: "declared one", type: "load" },
			],
			state,
		});
		const result = applyApplicability([untouched], {
			rules: [syntheticRule({ titles: ["declared one"] })],
		});

		assert.equal(result.matched.length, 0, state);
		assert.strictEqual(result.modules[0], untouched, state);
		assert.equal(result.modules[0].state, state, state);
	}
});

test("a module with only matched failures becomes not_applicable with a precise reason", () => {
	const onlySkips = moduleRecord({
		failed: 2,
		failures: [testFailure("declared one"), testFailure("declared two")],
		passed: 0,
		pending: 0,
	});
	const overlay = applyApplicability([onlySkips], {
		rules: [syntheticRule()],
	});
	const classified = overlay.modules[0];

	assert.equal(classified.state, "not_applicable");
	assert.equal(classified.failed, 0);
	assert.deepEqual(classified.failures, []);
	assert.equal(classified.passed, 0);
	assert.equal(classified.pending, 0);
	assert.equal(classified.notApplicableTests, 2);
	assert.equal(classified.notApplicableFailures.length, 2);
	assert.equal(
		classified.reason,
		"not_applicable: synthetic reason: upstream assertion does not apply",
	);
	assert.deepEqual(overlay.totalsPatch, {
		failed: 0,
		failedModules: 0,
		notApplicable: 1,
		notApplicableTests: 2,
	});

	// Finalization accepts a run whose only module is now not_applicable.
	const report = makeReport([onlySkips]);
	const finalizedOverlay = finalizeWithOverlay(report, {
		rules: [syntheticRule()],
	});

	assert.equal(finalizedOverlay.matched.length, 2);
	assert.equal(report.totals.failed, 0);
	assert.equal(report.totals.failedModules, 0);
	assert.equal(report.totals.notApplicable, 1);
	assert.equal(report.totals.notApplicableTests, 2);
	assert.equal(report.totals.modules, 1);
	assert.equal(report.ok, true);
	assert.deepEqual(report.warnings, []);

	// A failed module that still has pending tests keeps pending, not
	// not_applicable, while the matched failure is removed.
	const withPending = moduleRecord({
		failed: 1,
		failures: [testFailure("declared one")],
		passed: 0,
		pending: 2,
	});
	const pendingOverlay = applyApplicability([withPending], {
		rules: [syntheticRule({ titles: ["declared one"] })],
	});
	const pendingModule = pendingOverlay.modules[0];

	assert.equal(pendingModule.state, "pending");
	assert.equal(pendingModule.pending, 2);
	assert.equal(pendingModule.failed, 0);
	assert.equal(pendingModule.notApplicableTests, 1);
	assert.equal(pendingModule.reason, undefined);
	assert.deepEqual(pendingOverlay.totalsPatch, {
		failed: 0,
		failedModules: 0,
		notApplicableTests: 1,
		pendingModules: 1,
	});
});

test("unmatched and inactive rules are inert and never mask failures", () => {
	const unknownFailure = testFailure("unexpected unknown failure");
	const record = moduleRecord({
		failed: 2,
		failures: [testFailure("declared one"), unknownFailure],
		passed: 2,
	});

	// A typo'd title matches nothing: warning, no mutation, no masking.
	const typoOverlay = applyApplicability([record], {
		rules: [syntheticRule({ titles: ["declared one (typo)"] })],
	});

	assert.equal(typoOverlay.matched.length, 0);
	assert.strictEqual(typoOverlay.modules[0], record);
	assert.equal(typoOverlay.modules[0].state, "failed");
	assert.equal(typoOverlay.modules[0].failed, 2);
	assert.equal(typoOverlay.modules[0].failures.length, 2);
	assert.equal(typoOverlay.modules[0].notApplicableTests, undefined);
	assert.deepEqual(typoOverlay.totalsPatch, { notApplicableTests: 0 });
	assert.equal(typoOverlay.warnings.length, 1);
	assert.match(typoOverlay.warnings[0], /"synthetic-rule"/);
	assert.match(typoOverlay.warnings[0], /vs\/test\/sample\.test/);
	assert.match(typoOverlay.warnings[0], /matched no failed test/);
	assert.match(typoOverlay.warnings[0], /mask nothing/);

	// A partially wrong rule only removes the failures it really names.
	const partialOverlay = applyApplicability(
		[
			moduleRecord({
				failed: 2,
				failures: [
					testFailure("declared one"),
					testFailure("declared two"),
				],
				passed: 3,
			}),
		],
		{
			rules: [
				syntheticRule({
					titles: ["declared one", "declared two (typo)"],
				}),
			],
		},
	);
	const partialModule = partialOverlay.modules[0];

	assert.equal(partialOverlay.matched.length, 1);
	assert.equal(partialModule.state, "failed");
	assert.equal(partialModule.passed, 3);
	assert.equal(partialModule.failed, 1);
	assert.equal(partialModule.failures.length, 1);
	assert.equal(partialModule.failures[0].title, "declared two");
	assert.equal(partialModule.notApplicableTests, 1);
	assert.equal(partialOverlay.warnings.length, 1);
	assert.match(partialOverlay.warnings[0], /1 of 2 declared/);
	assert.match(partialOverlay.warnings[0], /declared two \(typo\)/);

	// A rule for a module absent from a partial run is skipped silently.
	const absentOverlay = applyApplicability(
		[moduleRecord({ module: "vs/other.test", passed: 1, state: "passed" })],
		{ rules: [syntheticRule()] },
	);

	assert.equal(absentOverlay.matched.length, 0);
	assert.deepEqual(absentOverlay.warnings, []);
	assert.deepEqual(absentOverlay.totalsPatch, { notApplicableTests: 0 });

	// An inactive condition is not an unmatched rule: no warning, no match.
	const brandRule = syntheticRule({
		requires: { brandProfile: "land-branded" },
	});
	const inactiveBrand = applyApplicability([record], {
		brandProfile: "upstream",
		rules: [brandRule],
	});

	assert.equal(inactiveBrand.matched.length, 0);
	assert.strictEqual(inactiveBrand.modules[0], record);
	assert.deepEqual(inactiveBrand.warnings, []);
	assert.deepEqual(inactiveBrand.totalsPatch, { notApplicableTests: 0 });
});

test("conditions: brandProfile, variant, capabilities and fixture digest are injectable", () => {
	const record = moduleRecord({
		failed: 1,
		failures: [testFailure("declared one")],
		passed: 4,
	});

	const brandRule = syntheticRule({
		requires: { brandProfile: "land-branded" },
	});

	assert.equal(
		applyApplicability([record], { rules: [brandRule] }).matched.length,
		1,
	);
	assert.equal(
		applyApplicability([record], {
			brandProfile: "land-branded",
			rules: [brandRule],
		}).matched.length,
		1,
	);
	assert.equal(
		applyApplicability([record], {
			brandProfile: "upstream",
			rules: [brandRule],
		}).matched.length,
		0,
	);
	assert.equal(
		applyApplicability([record], {
			env: { LAND_BRAND_PROFILE: "land-branded" },
			rules: [brandRule],
		}).matched.length,
		1,
	);
	assert.equal(
		applyApplicability([record], {
			env: { LAND_BRAND_PROFILE: "upstream" },
			rules: [brandRule],
		}).matched.length,
		0,
	);

	const variantRule = syntheticRule({
		requires: { variant: ["Full", "Minimal"] },
	});

	assert.equal(
		applyApplicability([record], { rules: [variantRule], variant: "Full" })
			.matched.length,
		1,
	);
	assert.equal(
		applyApplicability([record], {
			rules: [variantRule],
			variant: "Minimal",
		}).matched.length,
		1,
	);
	assert.equal(
		applyApplicability([record], {
			rules: [variantRule],
			variant: "RustOnly",
		}).matched.length,
		0,
	);
	assert.equal(
		applyApplicability([record], { rules: [variantRule] }).matched.length,
		0,
	);
	assert.equal(
		applyApplicability([record], {
			env: { LAND_VARIANT: "Full" },
			rules: [variantRule],
		}).matched.length,
		1,
	);

	const absentRule = syntheticRule({
		requires: { capabilities: { devContainerCli: false } },
	});

	assert.equal(
		applyApplicability([record], {
			capabilities: { devContainerCli: false },
			rules: [absentRule],
		}).matched.length,
		1,
	);
	assert.equal(
		applyApplicability([record], {
			capabilities: { devContainerCli: true },
			rules: [absentRule],
		}).matched.length,
		0,
	);
	assert.equal(
		applyApplicability([record], {
			capabilities: { devContainerCli: () => false },
			rules: [absentRule],
		}).matched.length,
		1,
	);
	assert.equal(
		applyApplicability([record], {
			capabilities: { devContainerCli: () => true },
			rules: [absentRule],
		}).matched.length,
		0,
	);

	const presentRule = syntheticRule({
		requires: { capabilities: { optionalTool: true } },
	});

	assert.equal(
		applyApplicability([record], {
			capabilities: { optionalTool: true },
			rules: [presentRule],
		}).matched.length,
		1,
	);
	assert.equal(
		applyApplicability([record], {
			capabilities: { optionalTool: false },
			rules: [presentRule],
		}).matched.length,
		0,
	);
	assert.equal(
		applyApplicability([record], {
			capabilities: { optionalTool: () => true },
			rules: [presentRule],
		}).matched.length,
		1,
	);
	assert.equal(
		applyApplicability([record], { capabilities: {}, rules: [presentRule] })
			.matched.length,
		0,
	);

	const sha = "a".repeat(64);
	const fixtureRule = syntheticRule({
		requires: { fixture: { path: "fixtures/sample.css", sha256: sha } },
	});

	assert.equal(
		applyApplicability([record], {
			capabilities: { fixtureDigest: () => sha },
			rules: [fixtureRule],
		}).matched.length,
		1,
	);
	assert.equal(
		applyApplicability([record], {
			capabilities: { fixtureDigest: sha.toUpperCase() },
			rules: [fixtureRule],
		}).matched.length,
		1,
	);
	assert.equal(
		applyApplicability([record], {
			capabilities: { fixtureDigest: () => "b".repeat(64) },
			rules: [fixtureRule],
		}).matched.length,
		0,
	);
	assert.equal(
		applyApplicability([record], {
			capabilities: { fixtureDigest: null },
			rules: [fixtureRule],
		}).matched.length,
		0,
	);
	assert.equal(
		applyApplicability([record], {
			fixturePath: "/does/not/exist.css",
			rules: [fixtureRule],
		}).matched.length,
		0,
	);

	// Multiple requirements are ANDed: one failing condition deactivates the rule.
	const combinedRule = syntheticRule({
		requires: {
			brandProfile: "land-branded",
			capabilities: { devContainerCli: false },
			variant: "Full",
		},
	});
	const context = {
		brandProfile: "land-branded",
		capabilities: { devContainerCli: false },
		variant: "Full",
	};

	assert.equal(
		applyApplicability([record], { ...context, rules: [combinedRule] })
			.matched.length,
		1,
	);
	assert.equal(
		applyApplicability([record], {
			...context,
			brandProfile: "upstream",
			rules: [combinedRule],
		}).matched.length,
		0,
	);
	assert.equal(
		applyApplicability([record], {
			...context,
			variant: "Minimal",
			rules: [combinedRule],
		}).matched.length,
		0,
	);
	assert.equal(
		applyApplicability([record], {
			...context,
			capabilities: { devContainerCli: true },
			rules: [combinedRule],
		}).matched.length,
		0,
	);
});

test("applyApplicability is pure: inputs are not mutated and results are deterministic", () => {
	const modules = [
		moduleRecord({
			failed: 3,
			failures: [
				testFailure("declared one"),
				testFailure("undeclared unknown failure"),
				testFailure("declared two"),
			],
			passed: 5,
		}),
		moduleRecord({
			failed: 0,
			failures: [],
			module: "vs/test/untouched.test",
			passed: 4,
			state: "passed",
		}),
		moduleRecord({
			failed: 0,
			failures: [],
			module: "vs/test/other.test",
			passed: 0,
			reason: "browser-only",
			state: "not_applicable",
		}),
	];
	const rules = [
		syntheticRule({ requires: { brandProfile: "land-branded" } }),
	];
	const modulesSnapshot = structuredClone(modules);
	const rulesSnapshot = structuredClone(rules);
	const overlay = applyApplicability(modules, { rules });

	assert.deepEqual(modules, modulesSnapshot);
	assert.deepEqual(rules, rulesSnapshot);
	assert.notStrictEqual(overlay.modules, modules);
	assert.strictEqual(overlay.modules[0] !== modules[0], true);
	assert.strictEqual(overlay.modules[1], modules[1]);
	assert.strictEqual(overlay.modules[2], modules[2]);
	assert.equal(modules[0].failed, 3);
	assert.equal(modules[0].failures.length, 3);
	assert.equal(modules[0].notApplicableTests, undefined);
	assert.equal(modules[0].notApplicableFailures, undefined);
	assert.equal(rules[0].titles.length, 2);

	// The matched entries carry no stack; the annotated failures keep evidence.
	assert.equal(overlay.matched.length, 2);
	assert.equal(overlay.modules[0].notApplicableFailures.length, 2);
	assert.equal(overlay.modules[0].failures.length, 1);

	const again = applyApplicability(modules, { rules });

	assert.deepEqual(again, overlay);
	assert.deepEqual(modules, modulesSnapshot);
});

test("malformed rules, profiles and arguments are rejected loudly", () => {
	const record = moduleRecord({
		failed: 1,
		failures: [testFailure("declared one")],
		passed: 1,
	});
	const apply = (rule) => applyApplicability([record], { rules: [rule] });

	assert.throws(
		() => apply(syntheticRule({ titlePatterns: ["("] })),
		/invalid title pattern/,
	);
	assert.throws(
		() =>
			apply(
				syntheticRule({ requires: { brandProfiles: "land-branded" } }),
			),
		/unknown requires key "brandProfiles"/,
	);
	assert.throws(
		() =>
			apply(
				syntheticRule({
					requires: { capabilities: { devContainerCli: "no" } },
				}),
			),
		/requires\.capabilities\.devContainerCli must be a boolean/,
	);
	assert.throws(
		() =>
			apply(
				syntheticRule({
					requires: { fixture: { path: "x.css", sha256: "abc" } },
				}),
			),
		/requires\.fixture\.sha256 must be a 64-character hex SHA-256/,
	);
	assert.throws(
		() => apply(syntheticRule({ reason: "  " })),
		/reason must be a non-empty string/,
	);
	assert.throws(
		() => apply(syntheticRule({ evidence: "" })),
		/evidence must be a non-empty string/,
	);
	assert.throws(
		() => apply(syntheticRule({ class: "flaky" })),
		/class must be one of/,
	);
	assert.throws(
		() => apply(syntheticRule({ titlePatterns: [], titles: [] })),
		/declares no title/,
	);
	assert.throws(
		() =>
			apply(syntheticRule({ titles: ["declared one", "declared one"] })),
		/duplicate title/,
	);
	assert.throws(
		() =>
			normalizeApplicabilityRules([
				syntheticRule(),
				syntheticRule({ module: "vs/test/other.test" }),
			]),
		/duplicate rule id/,
	);
	assert.throws(
		() => applyApplicability("not modules", { rules: [syntheticRule()] }),
		TypeError,
	);
	assert.throws(
		() => validateApplicabilityProfile([syntheticRule()], null),
		TypeError,
	);
	assert.throws(
		() =>
			loadApplicabilityProfile(
				path.join(os.tmpdir(), "no-such-applicability-profile.json"),
			),
		/cannot read applicability profile/,
	);
});

test("default devContainerCli capability check probes the filesystem and expects 0.91.0", (t) => {
	const root = fs.mkdtempSync(
		path.join(os.tmpdir(), "land-applicability-cli-"),
	);
	t.after(() => fs.rmSync(root, { force: true, recursive: true }));

	const writePackage = (dir, version) => {
		const packageDir = path.join(dir, "@devcontainers", "cli");

		fs.mkdirSync(packageDir, { recursive: true });
		fs.writeFileSync(
			path.join(packageDir, "devcontainer.js"),
			"// fixture\n",
			"utf8",
		);
		fs.writeFileSync(
			path.join(packageDir, "package.json"),
			JSON.stringify({ name: "@devcontainers/cli", version }),
			"utf8",
		);
	};

	// Staged layout: <root>/out/vs with <root>/node_modules.
	const stagedRoot = path.join(root, "staged");
	const stagedOut = path.join(stagedRoot, "out", "vs");
	const stagedNodeModules = path.join(stagedRoot, "node_modules");

	fs.mkdirSync(stagedOut, { recursive: true });
	writePackage(stagedNodeModules, DEV_CONTAINER_CLI_VERSION);

	const found = probeDevContainerCLI({ outDir: stagedOut });

	assert.equal(found.available, true);
	assert.equal(found.version, "0.91.0");
	assert.equal(found.expectedVersion, DEV_CONTAINER_CLI_VERSION);
	assert.equal(
		found.path,
		path.join(
			stagedNodeModules,
			"@devcontainers",
			"cli",
			"devcontainer.js",
		),
	);
	assert.ok(found.searched.includes(found.path));

	// Wrong version is not the capability the tests require.
	const wrongRoot = path.join(root, "wrong-version");
	const wrongModules = path.join(wrongRoot, "node_modules");

	writePackage(wrongModules, "0.90.0");
	const wrong = probeDevContainerCLI({ nodeModulesDir: wrongModules });

	assert.equal(wrong.available, false);
	assert.equal(wrong.version, "0.90.0");
	assert.equal(
		wrong.path,
		path.join(wrongModules, "@devcontainers", "cli", "devcontainer.js"),
	);

	// Absent package: unavailable.
	const absent = probeDevContainerCLI({
		nodeModulesDir: path.join(root, "absent", "node_modules"),
	});

	assert.equal(absent.available, false);
	assert.equal(absent.path, null);
	assert.equal(absent.version, null);
	assert.equal(absent.expectedVersion, DEV_CONTAINER_CLI_VERSION);

	// VSCODE_DEV_INJECT_NODE_MODULE_LOOKUP_PATH is honoured like the product.
	const injected = probeDevContainerCLI({
		env: { VSCODE_DEV_INJECT_NODE_MODULE_LOOKUP_PATH: stagedNodeModules },
	});

	assert.equal(injected.available, true);
	assert.equal(injected.path, found.path);

	// The default probe drives the rule when no capability is injected.
	const rule = syntheticRule({
		requires: { capabilities: { devContainerCli: false } },
	});
	const record = moduleRecord({
		failed: 1,
		failures: [testFailure("declared one")],
		passed: 4,
	});

	assert.equal(
		applyApplicability([record], {
			nodeModulesDir: stagedNodeModules,
			rules: [rule],
		}).matched.length,
		0,
	);
	assert.equal(
		applyApplicability([record], {
			nodeModulesDir: wrongModules,
			rules: [rule],
		}).matched.length,
		1,
	);
	assert.equal(
		applyApplicability([record], {
			nodeModulesDir: path.join(root, "absent"),
			rules: [rule],
		}).matched.length,
		1,
	);
});

test("default fixture digest check hashes the known defective fixture", (t) => {
	const root = fs.mkdtempSync(
		path.join(os.tmpdir(), "land-applicability-fixture-"),
	);
	t.after(() => fs.rmSync(root, { force: true, recursive: true }));

	const content = Buffer.from("/* fixture without a BOM */\n", "utf8");
	const digest = crypto.createHash("sha256").update(content).digest("hex");
	const fixtureFile = path.join(root, "some.css");

	fs.writeFileSync(fixtureFile, content);

	assert.equal(
		defaultFixtureDigest("vs/fixtures/some.css", {
			fixturePath: fixtureFile,
		}),
		digest,
	);

	const rule = syntheticRule({
		requires: { fixture: { path: "vs/fixtures/some.css", sha256: digest } },
	});
	const record = moduleRecord({
		failed: 1,
		failures: [testFailure("declared one")],
		passed: 4,
	});

	// With the fixturePath override and no injected capability, the default
	// SHA-256 check activates the rule; a mismatched known digest does not.
	assert.equal(
		applyApplicability([record], {
			fixturePath: fixtureFile,
			rules: [rule],
		}).matched.length,
		1,
	);
	assert.equal(
		applyApplicability([record], {
			fixturePath: fixtureFile,
			rules: [
				syntheticRule({
					requires: {
						fixture: {
							path: "vs/fixtures/some.css",
							sha256: "0".repeat(64),
						},
					},
				}),
			],
		}).matched.length,
		0,
	);

	// The real pinned fixture (and the staged copy) hash to the digest the
	// encoding rule declares, and it starts with 2F 2A rather than EF BB BF.
	const sourceFixture = path.join(
		REPO_ROOT,
		"Dependency",
		"Microsoft",
		"Dependency",
		"Editor",
		"src",
		...FIXTURE_REL.split("/"),
	);

	if (!fs.existsSync(sourceFixture)) {
		return;
	}

	assert.equal(
		defaultFixtureDigest(FIXTURE_REL, { repoRoot: REPO_ROOT }),
		FIXTURE_SHA256,
	);
	assert.deepEqual(
		[...fs.readFileSync(sourceFixture).subarray(0, 2)],
		[0x2f, 0x2a],
	);

	const encodingRule = normalizeApplicabilityRules(
		loadApplicabilityProfile(),
	).find((rule) => rule.id === "encoding-detectbom-utf8-upstream-fixture");

	assert.equal(encodingRule.requires.fixture.sha256, FIXTURE_SHA256);

	if (fs.existsSync(FULL2_PATH)) {
		const report = loadReport(FULL2_PATH);
		const outDir = report.target?.out;

		if (typeof outDir === "string" && outDir.length > 0) {
			assert.equal(
				defaultFixtureDigest(FIXTURE_REL, {
					outDir,
					repoRoot: REPO_ROOT,
				}),
				FIXTURE_SHA256,
			);
		}
	}

	// An unknown digest leaves the real encoding failure untouched and silent.
	if (fs.existsSync(JSCHARDET_PATH)) {
		const jschardet = loadReport(JSCHARDET_PATH);
		const overlay = applyApplicability(jschardet.modules, {
			capabilities: { fixtureDigest: () => "0".repeat(64) },
		});
		const encoding = moduleByID(overlay.modules, MODULE.encoding);

		assert.equal(overlay.matched.length, 0);
		assert.deepEqual(overlay.warnings, []);
		assert.equal(encoding.state, "failed");
		assert.equal(encoding.failed, 1);
		assert.equal(encoding.failures[0].title, "Encoding detectBOM UTF-8");
	}
});
