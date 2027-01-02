/**
 * # Script/Test/test/opt-in-gating.test.mjs: static invariants that tests stay
 * opt-in and never leak into a normal build.
 *
 * Every assertion reads authored manifests, build scripts, configs and sources
 * from the checkout; nothing is built, staged, compiled or executed. The suite
 * is a regression guard for the user directive "tests are tests": a default
 * build/dev/package must not run tests, compile the test-stage axis, stage
 * test-only dependencies or fixtures, or inherit test artifacts from an earlier
 * additive build.
 *
 * Run explicitly: `node --test Script/Test/test/opt-in-gating.test.mjs`.
 */

import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import { test } from "node:test";

import { Walk } from "../lib/source-tree.mjs";

import { REPO_ROOT } from "./helpers/fixture.mjs";

/** Read one authored file relative to the repository root. */
function read(Relative) {
	return fs.readFileSync(path.join(REPO_ROOT, Relative), "utf8");
}

/** Read one authored JSON file relative to the repository root. */
function readJSON(Relative) {
	return JSON.parse(read(Relative));
}

/**
 * Parse the `[features]` table of a Cargo manifest into `name -> value`, joining
 * continuation lines of a multi-line array. Comments are stripped.
 */
function featuresOf(Manifest) {
	const Lines = Manifest.split(/\r?\n/);

	const Features = new Map();

	let Inside = false;

	let Pending = null;

	for (const Raw of Lines) {
		const Line = Raw.replace(/#.*$/, "").trim();

		if (/^\[.+\]$/.test(Line)) {
			Inside = Line === "[features]";

			Pending = null;

			continue;
		}

		if (!Inside || Line === "") continue;

		if (Pending !== null) {
			Pending.Value += ` ${Line}`;

			if (Pending.Value.includes("]")) {
				Features.set(Pending.Name, Pending.Value);

				Pending = null;
			}

			continue;
		}

		const Match = /^([A-Za-z0-9_-]+)\s*=\s*(.*)$/.exec(Line);

		if (!Match) continue;

		if (Match[2].includes("[")) {
			if (Match[2].includes("]")) {
				Features.set(Match[1], Match[2]);
			} else {
				Pending = { Name: Match[1], Value: Match[2] };
			}
		} else {
			Features.set(Match[1], Match[2]);
		}
	}

	return Features;
}

/** Names inside a `[ ... ]` feature value. */
function featureNames(Value) {
	return [...Value.matchAll(/"([^"]+)"/g)].map((Match) => Match[1]);
}

/** Package scripts whose name marks a lifecycle, build or dev hook. */
const BUILD_HOOKS = [
	"preinstall",
	"install",
	"postinstall",
	"prepare",
	"prepack",
	"postpack",
	"prepublish",
	"prepublishOnly",
	"build",
	"Run",
];

/** Commands that would run tests or enable the test axis from a build hook. */
const TEST_INVOCATION =
	/vitest|cargo\s+test|node\s+--test|Script\/Test|Element\/Rest\/Test|TestHarness|selftest\.mjs|LandTestMode|TestStage|Test:Upstream|Test:Oracle|Test:Mountain|Test:Cocoon|Test:Build/;

/** Test-only packages the upstream editor keeps in `devDependencies`. */
const TEST_ONLY_PACKAGES = [
	"@anthropic-ai/claude-agent-sdk",
	"@vscode/diff",
	"@xterm/xterm",
	"@vscode/iconv-lite-umd",
	"asar",
	"jschardet",
	"mocha",
	"sinon",
	"sinon-test",
];

test("Maintain and Rest TestStage features are off by default and absent from profiles", () => {
	const Maintain = featuresOf(read("Element/Maintain/Cargo.toml"));

	assert.equal(Maintain.get("TestStage"), "[]");

	assert.equal(
		Maintain.has("default"),
		false,
		"Maintain must not declare a default feature set that could include TestStage",
	);

	const Rest = featuresOf(read("Element/Rest/Cargo.toml"));

	assert.equal(Rest.get("default"), "[]");

	assert.equal(Rest.get("TestStage"), "[]");

	assert.ok(!featureNames(Rest.get("default")).includes("TestStage"));

	const Profiles = Walk(REPO_ROOT, {
		Extensions: [""],
		Exclude: [
			".cargo",
			".config",
			".git",
			".github",
			".ruff_cache",
			".vscode",
			"Dependency",
			"Documentation",
			"Element",
			"Model",
			"node_modules",
			"patches",
			"Require",
			"Script",
			"Substrate",
			"Target",
			"TelemetryStack",
		],
	})
		.filter((File) => path.dirname(File) === REPO_ROOT)
		.map((File) => path.basename(File))
		.filter((Name) => Name.startsWith(".env.Land"));

	assert.ok(Profiles.length > 0, "profile files exist");

	for (const Name of Profiles) {
		const Text = read(Name);

		assert.ok(
			!/^\s*CargoFeatures\s*=.*\b(TestStage|TestBuild)\b/m.test(Text),
			`${Name} must not enable a test feature in CargoFeatures`,
		);

		assert.ok(
			!/^\s*LandTestMode\s*=\s*(1|on|true|yes)\b/im.test(Text),
			`${Name} must not enable LandTestMode`,
		);
	}
});

test("Rest compiles the test stage only under the TestStage feature", () => {
	const Library = read("Element/Rest/Configuration/Source/Library.rs");

	assert.match(
		Library,
		/#\[cfg\(feature = "TestStage"\)\]\s*pub mod Test;/,
		"Rest's Test module must be behind the TestStage feature",
	);

	const Manifest = read("Element/Rest/Cargo.toml");

	assert.match(
		Manifest,
		/\[\[test\]\]\s*name = "TestBuild"[\s\S]*?required-features = \["TestStage"\]/,
		"the TestBuild target is declared only with TestStage",
	);

	const Run = read("Element/Rest/Configuration/Source/Server/Run/Fn.rs");

	assert.match(
		Run,
		/#\[cfg\(feature = "TestStage"\)\]\s*let TestMode =/,
		"TestMode is compiled only with TestStage",
	);

	assert.match(
		Run,
		/#\[cfg\(not\(feature = "TestStage"\)\)\]\s*if matches!\(/,
		"a binary without TestStage refuses a truthy LandTestMode loudly",
	);

	const CallSites = [...Run.matchAll(/crate::Test::Stage::Run::Fn\(/g)];

	assert.equal(CallSites.length, 1, "one stage call site");

	const Before = Run.slice(
		Math.max(0, CallSites[0].index - 400),
		CallSites[0].index,
	);

	assert.match(
		Before,
		/#\[cfg\(feature = "TestStage"\)\]\s*if TestMode \{/,
		"the stage call is compiled and reached only when TestStage is on",
	);
});

test("Maintain refuses the ambient test axis without TestStage and surfaces the refusal", () => {
	const Axis = read(
		"Element/Maintain/Configuration/Source/Build/Driver/CLI/Environment/Test_Build.rs",
	);

	assert.match(
		Axis,
		/cfg!\(feature = "TestStage"\)/,
		"the axis is inert without the TestStage feature",
	);

	assert.match(
		Axis,
		/if !ENABLED \{[\s\S]*?was built without the[\s\S]*?TestStage/,
		"a truthy ambient LandTestMode is refused without the feature",
	);

	const Server = read(
		"Element/Maintain/Configuration/Source/Build/Driver/CLI/Stage/Server.rs",
	);

	assert.match(
		Server,
		/if Test_Enabled && !Rest_Features\.iter\(\)\.any\(\|Each\| Each == "TestStage"\) \{/,
		"TestStage is added to the Rest build only for an enabled axis",
	);

	const Resolve = read(
		"Element/Maintain/Configuration/Source/Build/Driver/CLI/Resolve/Build.rs",
	);

	assert.match(
		Resolve,
		/Test_Build::Publish\([\s\S]{0,300}?\.map_err\(Enum::Refused\)\?;/,
		"the resolved axis refusal propagates instead of being swallowed",
	);

	assert.match(
		Resolve,
		/if Argument\.Test \{[\s\S]*?LandTestMode[\s\S]*?"1"/,
		"--Test is the explicit flag that turns the axis on",
	);
});

test("Rest purges stale test artifacts from additive staging before product phases", () => {
	const Run = read("Element/Rest/Configuration/Source/Server/Run/Fn.rs");

	const Copy = Run.indexOf("Staging::Copy_Tree::Fn(");

	const Purge = Run.indexOf("Purge_Test_Artifacts(StagingRoot)?;");

	const Compile = Run.indexOf("Compiler::Lifecycle::Run::Fn::Fn(");

	assert.ok(
		Copy > 0 && Purge > Copy && Compile > Purge,
		"copy -> purge -> compile",
	);

	for (const Marker of [
		"out/vs/land-test",
		"test-runtime",
		"test-runtime.json",
		"Is_Test_Module",
	]) {
		assert.ok(Run.includes(Marker), `purge covers ${Marker}`);
	}

	assert.match(
		Run,
		/fn Additive_Product_Build_Purges_Stale_Test_Artifacts/,
		"the invariant is covered by an authored unit test",
	);
});

test("Rest product placement skips packages that upstream keeps as devDependencies", () => {
	const Dependency = read(
		"Element/Rest/Configuration/Source/Server/Dependency.rs",
	);

	assert.match(
		Dependency,
		/"devDependencies"/,
		"the dependency scan reads devDependencies",
	);

	assert.match(
		Dependency,
		/Dev_Only_Packages_Are_Not_Placed_From_Dynamic_Imports/,
		"dev-only placement refusal is covered by an authored unit test",
	);
});

test("test-only root pins stay devDependencies and no lifecycle hook runs tests", () => {
	const Root = readJSON("package.json");

	for (const Name of TEST_ONLY_PACKAGES) {
		assert.ok(
			Object.hasOwn(Root.devDependencies, Name),
			`${Name} stays a root devDependency`,
		);

		assert.ok(
			!Object.hasOwn(Root.dependencies ?? {}, Name),
			`${Name} is never a root product dependency`,
		);
	}

	for (const Hook of BUILD_HOOKS) {
		const Command = Root.scripts?.[Hook];

		if (Command === undefined) continue;

		assert.doesNotMatch(
			Command,
			TEST_INVOCATION,
			`root ${Hook} must not invoke tests`,
		);
	}

	for (const Script of [
		"Test:Upstream",
		"Test:Upstream:Browser",
		"Test:Upstream:Node",
		"Test:Upstream:Self",
		"Test:Oracle:Electron",
	]) {
		assert.ok(
			Root.scripts[Script],
			`${Script} is an explicit opt-in script`,
		);
	}
});

test("Element package build and lifecycle hooks never invoke tests", () => {
	for (const Relative of [
		"Element/Cocoon/package.json",
		"Element/Sky/package.json",
		"Element/Wind/package.json",
		"Element/Worker/package.json",
		"Element/Common/package.json",
		"Element/Echo/package.json",
		"Element/Rest/package.json",
	]) {
		const Manifest = readJSON(Relative);

		for (const Hook of BUILD_HOOKS) {
			const Command = Manifest.scripts?.[Hook];

			if (Command === undefined) continue;

			assert.doesNotMatch(
				Command,
				TEST_INVOCATION,
				`${Relative} ${Hook} must not invoke tests`,
			);
		}
	}

	const Rest = readJSON("Element/Rest/package.json");

	for (const Name of [
		"@anthropic-ai/claude-agent-sdk",
		"asar",
		"mocha",
		"sinon",
		"sinon-test",
	]) {
		assert.ok(
			!Object.hasOwn(Rest.dependencies ?? {}, Name),
			`${Name} is not a Rest product dependency`,
		);
	}
});

test("turbo build pipelines do not depend on test", () => {
	const Turbo = readJSON("turbo.json");

	for (const Task of ["Run", "prepublishOnly"]) {
		const Definition = Turbo.tasks[Task];

		assert.ok(Definition, `${Task} task exists`);

		for (const Dependency of Definition.dependsOn ?? []) {
			assert.doesNotMatch(
				Dependency,
				/(^|\^)test$/,
				`turbo ${Task} must not depend on test`,
			);
		}

		assert.ok(
			Definition.inputs?.includes("!**/Test/**") &&
				Definition.inputs?.includes("!**/tests/**"),
			`turbo ${Task} excludes Test inputs`,
		);
	}
});

test("Tauri build and dev hooks do not run tests", () => {
	for (const Relative of [
		"Element/Mountain/tauri.conf.json",
		"Element/Mountain/tauri.conf.prod.json",
	]) {
		const Build = readJSON(Relative).build ?? {};

		for (const Key of [
			"beforeBuildCommand",
			"beforeBundleCommand",
			"beforeDevCommand",
		]) {
			const Command = Build[Key] ?? "";

			assert.doesNotMatch(
				Command,
				TEST_INVOCATION,
				`${Relative} build.${Key} must not run tests`,
			);
		}
	}
});

test("Mountain default features do not enable the test-only gates", () => {
	const Features = featuresOf(read("Element/Mountain/Cargo.toml"));

	const Default = featureNames(Features.get("default") ?? "[]");

	for (const Gate of [
		"Test",
		"TestStage",
		"TestBuild",
		"ReactorTestProvider",
	]) {
		assert.ok(!Default.includes(Gate), `Mountain default excludes ${Gate}`);
	}

	assert.equal(Features.get("Test"), "[]");

	assert.ok(
		!featureNames(Features.get("ReactorBackend") ?? "[]").includes("Test"),
		"the ReactorBackend umbrella never enables the Test gate",
	);
});

test("declared product build scripts never run tests or enable the test axis", () => {
	const Scripts = [
		"Element/Air/Configuration/Build.rs",
		"Element/Cache/Configuration/Build.rs",
		"Element/Common/Configuration/Build.rs",
		"Element/Echo/Configuration/Build.rs",
		"Element/Exchange/Configuration/Build.rs",
		"Element/Grove/Configuration/Build.rs",
		"Element/Maintain/Configuration/Build.rs",
		"Element/Maintain/Intake/Configuration/Build.rs",
		"Element/Mist/Configuration/Build.rs",
		"Element/Mountain/Configuration/Build.rs",
		"Element/Mountain/Lower/Configuration/Build.rs",
		"Element/Rest/Configuration/Build.rs",
		"Element/SideCar/Configuration/Build.rs",
		"Element/Vine/Configuration/Build.rs",
	];

	for (const Relative of Scripts) {
		const Text = read(Relative);

		for (const Forbidden of [
			/cargo\s+test/,
			/vitest/,
			/node\s+--test/,
			/Script\/Test/,
			/LandTestMode/,
			/TestStage/,
		]) {
			assert.doesNotMatch(
				Text,
				Forbidden,
				`${Relative} must not invoke tests or the test axis`,
			);
		}
	}
});

test("pnpm workspace excludes Test directories from default install", () => {
	const Workspace = read("pnpm-workspace.yaml");

	assert.match(
		Workspace,
		/^\s*-\s*["']?!?\*\*\/Test\/\*\*["']?\s*$/m,
		"Test/ directories are never workspace packages",
	);

	assert.match(
		Workspace,
		/^\s*-\s*["']?!?\*\*\/tests\/\*\*["']?\s*$/m,
		"tests/ directories are never workspace packages",
	);
});

test("Sky build inputs cannot pick up the TestHarness", () => {
	const Astro = read("Element/Sky/astro.config.ts");

	assert.doesNotMatch(Astro, /TestHarness|land-test/);

	const Sky = readJSON("Element/Sky/package.json");

	for (const [Name, Command] of Object.entries(Sky.scripts ?? {})) {
		// Explicit test/gate scripts are the opt-in entry points, not build
		// inputs; every other script (Run, prepublishOnly, build, ...) must
		// stay clear of the harness and of vitest.
		if (/^(test|gate)(:|$)/i.test(Name)) continue;

		assert.doesNotMatch(
			Command,
			/TestHarness|land-test|vitest|selftest\.mjs/i,
			`Sky script ${Name} must not reference the harness or run vitest`,
		);
	}

	const Source = path.join(REPO_ROOT, "Element/Sky/Source");

	for (const At of Walk(Source, {
		Extensions: [".ts", ".js", ".mjs", ".astro", ".json"],
		Exclude: ["TestHarness", "node_modules"],
	})) {
		const Text = fs.readFileSync(At, "utf8");

		assert.doesNotMatch(
			Text,
			/TestHarness|land-test|vendor\/mocha/,
			`${path.relative(REPO_ROOT, At)} must not import the harness`,
		);
	}
});
