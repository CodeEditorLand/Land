# Land shared test runtime harness (`Script/Test`)

Thin shared runtime harness for upstream VS Code tests staged by Rest
(`LandTestMode=1`) into Land's compiled tree. It runs real Mocha against the
staged manifest, reuses upstream Node-runner globals and exclusion rules, and
emits one machine-readable report shape for every lane. Owner-specific assets
and entry points live with their owning Element (see "Owner-local entry points"
below); this directory keeps only the generic `lib/**`, `lanes/**`, `run.mjs`,
`test/**` and this README.

## Layout

| File                                | Role                                                                                                                                                                                           |
| ----------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `Script/Test/run.mjs`               | CLI entry point: SideCar Node selection, node/browser/electron lanes, bounded `--jobs` shard fan-out and merge.                                                                                |
| `Script/Test/lib/manifest.mjs`      | Tolerant, versioned manifest reader; module-id/layer helpers; `--out` resolution.                                                                                                              |
| `Script/Test/lib/eligibility.mjs`   | Upstream Node exclusion globs and `nodeEligibility()` with explicit reasons.                                                                                                                   |
| `Script/Test/lib/report.mjs`        | `land.test.report.v1` builder, totals, `ok`, `mergeShardReports()`, JSON writer.                                                                                                               |
| `Script/Test/lib/applicability.mjs` | Declarative post-run applicability overlay (`land.test.applicability.v1`): classify named failed tests as `not_applicable`, preserve passes/unknown failures, totals patch, provenance digest. |
| `Script/Test/lib/node-lane.mjs`     | Real Mocha TDD Node lane, upstream globals, Node runtime gate, SideCar runtime resolution, per-module isolation, sharding and overlay integration.                                             |
| `Script/Test/lib/external.mjs`      | Shared adapter for browser/WebView and Electron-oracle host reports.                                                                                                                           |
| `Script/Test/lanes/browser.mjs`     | Browser/WebView lane over the Sky TestHarness (headless CDP or Tauri DebugREPL).                                                                                                               |
| `Script/Test/lanes/electron.mjs`    | Electron-oracle lane seam: stub, exits 3 until a host adapter is wired.                                                                                                                        |
| `Script/Test/test/*.test.mjs`       | Node-built-in `node:test` self-tests with tiny temporary fixtures (no Land build needed; nothing written under `Target`).                                                                      |

The default applicability profile is owner-local:
`Element/Rest/Test/Upstream/Applicability/land.json` (the audited Land profile:
8 rules / 86 declarations for intentional variant, branding,
environment-prerequisite and known-upstream-defect cases). The Electron oracle
driver is owner-local at `Element/Rest/Test/Upstream/ElectronOracle.mjs`.

### Owner-local entry points

| Owner                         | Entry points                                                                                                                                                                                                                                                                                                                                                                                                                                                                                 |
| ----------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Rest (upstream VS Code tests) | `Element/Rest/Test/Upstream/Run.mjs` (spawns this shared `Script/Test/run.mjs` with Rest defaults: `--out Element/Rest/Target/Microsoft/VSCode/out/vs`, `--applicability-profile Element/Rest/Test/Upstream/Applicability/land.json`), `Element/Rest/Test/Upstream/Build.ps1`, `Element/Rest/Test/Upstream/Applicability/land.json`, `Element/Rest/Test/Upstream/ElectronOracle.mjs`, `Element/Rest/Test/Upstream/ElectronOracle/selftest.mjs`, `Element/Rest/Test/Upstream/ServerSmoke.mjs` |
| Mountain                      | `Element/Mountain/Test/Run.ps1` + `Element/Mountain/Test/App/**`                                                                                                                                                                                                                                                                                                                                                                                                                             |
| Cocoon                        | vitest via `pnpm --filter @codeeditorland/cocoon test`                                                                                                                                                                                                                                                                                                                                                                                                                                       |
| Sky workbench harness         | `Element/Sky/Source/Workbench/TestHarness/selftest.mjs`                                                                                                                                                                                                                                                                                                                                                                                                                                      |

## CLI

```powershell
node Script/Test/run.mjs --lane node --out Element/Rest/Target/Microsoft/VSCode/out/vs `
  --variant Full --module vs/base/test/common/strings.test --grep "strings" --json Target/tmp/land-test/strings.json
```

```
node Script/Test/run.mjs --lane <node|browser|electron> --out <compiled out/vs or package Static/Application/vs> [options]
  --lane <name>       node (real Mocha TDD; default), browser or electron (stubs until a host adapter is wired)
  --out <dir>         compiled out/vs or package Static/Application/vs (also accepts the parent containing vs/land-test)
  --variant <name>    package variant identity recorded in the report (default: $LAND_TEST_VARIANT or null)
  --module <id>       only this manifest module id; repeatable, comma-separated values allowed
  --grep <text>       only tests whose full title matches (string or /regex/flags)
  --json <path>       report path; '-' prints only the report to stdout
                      (default: Target/tmp/land-test/<lane>.report.json under the Land root)
  --timeout <ms>      Mocha test timeout (default 5000; 30000 when BUILD_ARTIFACTSTAGINGDIRECTORY/GITHUB_WORKSPACE is set)
  --reporter <name>   Mocha console reporter for the node lane, or 'none' (default: spec)
  --include-tests     include per-test outcomes in each module entry (larger report)
  --jobs <n>          node lane: run n bounded shard child processes (1..32) and merge into one report (default 1)
  --shard <i>/<n>     node lane: run only shard i (0-based) of n directly (CI matrix); --jobs runs all n and merges
  --node <path>       node executable for the node lane (default: newest SideCar runtime; env LAND_TEST_NODE also wins)
  --applicability-profile <path>  declarative applicability profile (default Element/Rest/Test/Upstream/Applicability/land.json)
  --no-applicability  disable the post-run applicability overlay (for example to inspect raw upstream failures)
  --help, -h
```

Exit codes: `0` ok; `1` test/run failure (failing tests/hooks, load error,
missing module, unexpected zero tests, Node < 24); `2` usage or manifest error;
`3` lane host adapter not wired (browser/electron stubs).

`--out` may point at `.../out/vs`, `.../out`, `.../Static/Application/vs`, or
`.../Static/Application`; the manifest is located at
`<vs>/land-test/manifest.json`.

### Node runtime (SideCar)

For `--lane node`, `run.mjs` resolves the newest provisioned SideCar Node
runtime by highest numeric major under `Element/SideCar/<triple>/NODE/<major>/`
(`node.exe` on Windows, `bin/node` on POSIX; triple mapping matches Maintain's
`Target::Detect`). It re-executes itself once under that executable, so
`nodeVersion` and `nodeRuntime` in the report name the runtime that actually ran
the tests (v24.24.0 on the audited host). Precedence: `--node <path>` /
`LAND_TEST_NODE` (explicit, must exist) → newest SideCar runtime → current
process. `LAND_TEST_NO_SIDECAR=1` keeps the current process runtime. A SideCar
runtime older than the upstream required major is refused by the normal version
gate rather than silently bypassed.

## Opt-in test build

**Default-off gates.** Nothing in `Script/Test` runs from a normal/default build
or package: the harness is an explicitly invoked program/script (`run.mjs`,
`lanes/browser.mjs`, the owner-local Rest entry points such as
`Element/Rest/Test/Upstream/Run.mjs` and `ElectronOracle.mjs`, or the explicit
`Test:Upstream*` package scripts). The build-side gates stay owned by their
elements: Rest compiles/stages tests, `test-runtime.json`, curated fixtures and
test-only packages only when `LandTestMode=1` (unset/0 skips discovery,
compilation, harness staging and refuses to package a tree containing
`vs/land-test`); Electron oracle requires `LAND_ELECTRON_ORACLE=1`; the browser
harness copy is opt-in (`--stage-harness`, default false). Runner-side features
are opt-in too: `--jobs` defaults to 1, `--shard` defaults to 1/1, `--node`
defaults to the SideCar runtime only when the runner is already invoked, and the
applicability overlay runs only inside an explicit Node-lane invocation
(`--no-applicability` disables it). No test-only dependency or fixture is staged
by a default build.

Normal developer and product builds do nothing test-related. The single gate is
`LandTestMode=1`; unset builds publish `LandTestMode=0`, skip discovery,
compilation and harness staging, and refuse to package a tree containing
`vs/land-test`.

```powershell
# Test-staged compiled tree: all 3,430 upstream unit files + helpers/fixtures.
$env:LandTestMode = '1'
$env:LandTestRoots = 'all'
cargo run -p Maintain -- Build --Profile debug-bundled -- --no-bundle
Remove-Item Env:LandTestMode, Env:LandTestRoots

# Real Mocha, Node-selected subset. Uses newest SideCar Node >= 24 (or --node).
pnpm Test:Upstream:Node -- --out Element/Rest/Target/Microsoft/VSCode/out/vs --variant Full

# Parallel shard fan-out (bounded 1..32) merged into the same canonical report.
node Script/Test/run.mjs --lane node --out Element/Rest/Target/Microsoft/VSCode/out/vs --variant Full --jobs 4

# Real Mocha in a headless installed browser (standalone), or a Tauri DebugREPL.
pnpm Test:Upstream:Browser -- --out Element/Rest/Target/Microsoft/VSCode/out/vs --variant Full
$env:LAND_TEST_BROWSER_MODE = 'tauri'; $env:LAND_REPL_PORT = '5051'

# Package a profile through the typed Build owner after the build stages.
# `--Test` turns on the opt-in upstream test staging axis for the build; the
# package itself is produced by `Build::Package::Stage::Stage_Package`.
cargo run -q -p Maintain -- Build --Profile debug-bundled --Test --Package

# Or materialize/verify an already-built profile directly.
cargo run -q -p Maintain -- Build Package Stage --Profile debug-bundled
cargo run -q -p Maintain -- Build Package Verify --PackageRoot <package dir>

# Electron oracle is separately gated and never runs automatically.
$env:LAND_ELECTRON_ORACLE = '1'
pnpm Test:Oracle:Electron -- check
```

Test-build identity (`mode + roots + harness`) is part of Rest's reuse marker,
the frontend fingerprint and the bundle-cache fingerprint. Production/release
profiles refuse test staging. Packaging is owned by `Build::Package`
(`Maintain Build Package Stage|Verify|Probe|Ledger`; `Maintain Build --Package`
stages after the build). The typed package owner does not yet derive test-build
evidence, so packages record `buildKind=product` and `test: null`; there is no
`built-test` root and packaging does not refuse a tree containing
`vs/land-test`.

## Manifest contract

Rest `Test::Stage::Manifest` writes `<out>/vs/land-test/manifest.json`. The
current staging code emits schema 2 (the earlier schema 1 is still accepted):

```json
{
	"schema": 2,
	"generator": "Rest Test::Stage",
	"selector": "vs/base/test/common",
	"roots": ["vs/base/test/common"],
	"harness": ["harness.html", "runner.js", "bridge.js", "assert.js"],
	"summary": {
		"tests": 1,
		"helpers": 0,
		"node": 1,
		"browser": 0,
		"electron": 1,
		"electronOnly": 0
	},
	"modules": [
		{
			"compiled": true,
			"status": "compiled",
			"bytes": 1234,
			"module": "vs/base/test/common/strings.test",
			"output": "vs/base/test/common/strings.test.js",
			"source": "vs/base/test/common/strings.test.ts",
			"layer": "common",
			"kind": "test",
			"host": {
				"node": true,
				"browser": false,
				"electron": true,
				"electronOnly": false
			},
			"requirements": {
				"nodeBuiltin": false,
				"electron": false,
				"sinon": true,
				"sinonTest": false,
				"css": false,
				"fileAccess": false,
				"fixture": false
			}
		}
	]
}
```

- `module`: module id without `.ts`/`.js`, relative to the compiled `out` root
  (e.g. `vs/base/test/common/strings.test`). The compiled file is
  `<vs>/base/test/common/strings.test.js`.
- `layer`: Rest's `Test::Stage::Layer` value: `common`, `browser`, `node`,
  `electron` (any `electron*` segment) or `unknown`.
- `kind`: `test` today. Only `test`/`unit` are runnable; other kinds are
  reported `not_applicable`.
- `host` (schema 2): `{node, browser, electron, electronOnly}` booleans from
  Rest's `Test::Stage::Classify` — which upstream unit runners select the module
  and can load its direct requirements. The Node lane treats the true keys as
  explicit host eligibility, so `host.node: false` modules (CSS or `electron`
  imports, browser/electron layers, named exclusions) are reported
  `not_applicable` with the host list as the reason. `requirements` flags are
  informational for the runner today; `sinon` resolves from the root
  devDependency, while `sinon-test` is not linked (a module importing it will
  surface a load error until that package is added).
- `output` is the compiled path relative to the `out` root (`vs/...js`);
  `source`, `compiled`, `status`, `bytes`, `selector`, `summary` and
  `requirements` are ignored by the runner but tolerated.
- `roots`, `harness`, `generator`: recorded in the report metadata; the runner
  never scans the tree for tests — only manifest entries are considered.

### Tolerant parsing (schema in flux)

The reader accepts schema `1` (the original `{module, layer, kind}` shape) and
schema `2` (Rest's current `{module, layer, kind, host:{...}, requirements}`
shape) as numeric, numeric string, `v1`, or `land.test.manifest.v2`. Unknown
future schemas are refused rather than guessed at; a missing schema is assumed
to be 1 with a warning. Tolerated aliases:

- module id: `module`, `id`, `moduleID`, `path`, `name`, `file`, or a bare
  string entry; `.js`/`.ts` suffixes, `./`, leading `/`, backslashes and a
  leading `src/` are normalised away.
- host eligibility: `hosts`, `eligibleHosts`, `hostEligibility`, `eligible`,
  `lanes`, or `host`, as a string, string array, or boolean map (`host` is the
  schema-2 boolean map above). Explicit host eligibility overrides the layer
  heuristic; upstream exclusion globs still apply.
- modules array alias: `testModules` / `tests`; roots may be a single string.
- duplicate module ids keep the first entry and add a warning.

## Node lane

- **Real Mocha TDD**: `new Mocha({ ui: "tdd", grep, timeout })`; each compiled
  module is imported as ESM and loaded through Mocha's `EVENT_FILE_PRE_REQUIRE`
  / `EVENT_FILE_REQUIRE` / `EVENT_FILE_POST_REQUIRE` suite events, the same
  protocol as upstream `test/unit/node/index.ts`.
- **Upstream globals**: `_VSCODE_FILE_ROOT` (URL of the compiled `out` root, the
  parent of `vs`), `_VSCODE_PRODUCT_JSON`, `_VSCODE_PACKAGE_JSON`,
  `_VSCODE_NLS_MESSAGES` (when `<out>/nls.messages.json` exists),
  `__readFileInTests`, `__writeFileInTests`, `__readDirInTests`,
  `__unlinkInTests`, `__mkdirPInTests`. Product/package JSON resolve from the
  tree around `--out`, then the pinned upstream Editor tree, then the Land root.
  The compiled product `vs/base/common/errors.js` `setUnexpectedErrorHandler` is
  installed when present (upstream's `Errors` check is reported as a top-level
  error instead of a synthetic test).
- **Runtime gate**: upstream `remote/package.json` `nativeBuild.target` is
  `24.23.0`, so the required major is 24. `run.mjs` prefers the newest numeric
  SideCar runtime (v24.24.0 on the audited host; see above) and records both
  `nodeVersion` and
  `nodeRuntime { source, executable, version, major, triple? }`. Node < 24 is
  refused with exit 1 and a clear error (no bypass flag or env var).
- **Declarative applicability overlay**: after all modules run and unexpected
  process errors are reconciled, `runNodeLane` applies
  `Element/Rest/Test/Upstream/Applicability/land.json`
  (`land.test.applicability.v1`) to the assembled module records. Only failed
  tests of `type: "test"` named by an active rule (exact title or regex, with
  optional `requires` on brandProfile/variant/capabilities/fixture SHA-256) are
  reclassified: they are removed from `failures`/`failed`, recorded in
  `notApplicableTests` / `notApplicableFailures` with rule id, class, reason and
  evidence, and a module with remaining passes stays `passed` (a module with
  only matched failures becomes `not_applicable` with a reason). Hooks,
  load/timeout/missing/empty failures, passes and unknown failures are never
  masked. `finalizeReport` recomputes totals/`ok`, then
  `totals.notApplicableTests` is added; the report records
  `applicability { schema, profile, digest, matched }`. A missing or malformed
  profile degrades to an `applicability overlay skipped: ...` warning and masks
  nothing. `--no-applicability` disables classification;
  `--applicability-profile <path>` selects another profile (tests use this).
  Rules for modules absent from a partial run are skipped; a rule that declares
  a title which matches no failed test in a present module emits a warning.
- **Speed, sharding and isolation**: the manifest and `test-runtime.json` are
  read once per lane process; the fixture root (upstream `src` links, merged
  product + test-runtime `node_modules`, curated fixture overlay) is prepared
  once per process and cleaned in `finally`. `--jobs n` spawns at most n bounded
  shard children (each with its own fixture root and module globals); shard `i`
  runs runnable module `index % n === i`. Host-inapplicable/missing entries are
  carried by every shard and collapsed by `mergeShardReports`, which recomputes
  totals/`ok`, de-duplicates errors/warnings, restores canonical manifest order
  and makes the global zero-selection decision once. `--shard i/n` runs one
  slice directly for a CI matrix. The browser lane's `stageHarness` is
  write-if-changed: byte-identical vendor/harness assets are not recopied on
  repeated `--stage` runs, while stale files are restored.
- **Selection**: only manifest modules are run. `--module` selects by manifest
  id (repeatable/comma-separated); an id not in the manifest is a `missing`
  module failure. `--grep` follows Mocha full-title matching; modules with no
  matching tests become `filtered` (not failures), but if no test matches
  overall the run fails with `grep ... matched no tests`.
- **Exclusions** (from upstream `test/unit/node/index.ts`, verbatim):
    - `**/{browser,electron-browser,electron-main,electron-utility}/**/*.test.js`
    - `**/vs/platform/environment/test/node/nativeModules.test.js`
    - `**/vs/base/parts/storage/test/node/storage.test.js`
    - `**/vs/workbench/contrib/testing/test/**`
    - `**/vs/sessions/test/web.test.js`
    - Plus the upstream test glob `**/test/**/*.test.js` (non-matching paths are
      `not_applicable`).
- **not_applicable**: `layer: "browser"` and `layer: "electron"` (and any module
  matched by the globs or excluded by explicit hosts) are reported
  `not_applicable` with a `reason`, with zero counts and no loading. They are
  never counted as passed. If every selected module is `not_applicable`, the run
  is an expected empty run (`ok: true`, `passed: 0`); any other zero-test
  outcome fails.
- **Failures**: failing tests/hooks, module load errors (`state: "error"`),
  missing compiled modules (`state: "missing"`), and modules that register no
  tests without grep (`state: "empty"`) fail the run. A module load error does
  not stop the remaining modules from loading, so the report is complete; the
  run still exits 1.

### Dependency choice

Root `package.json` now pins `mocha: "12.0.3"` and `sinon: "22.1.0"` as
devDependencies — the versions already present in the workspace pnpm store.
Upstream pins Mocha 10.8.2 / sinon 12; Mocha 12.0.3 was verified compatible with
the upstream event-loading protocol, TDD interface, globals and grep semantics
in the self-tests. `sinon` 22.1.0 is linked at the root so compiled upstream
common tests that `import sinon from "sinon"` resolve from the compiled `out`
tree. No other dependencies were added; the glob matcher is dependency-free.
`pnpm install --prefer-offline --ignore-scripts` linked both from the store (the
offline metadata mirror lacked mocha, so registry metadata was fetched; packages
themselves were reused).

## Report schema (`land.test.report.v1`)

```json
{
	"schema": "land.test.report.v1",
	"generatedAt": "2026-12-27T12:00:00.000Z",
	"lane": "node",
	"variant": "Full",
	"package": { "name": "@codeeditorland/land", "version": "0.0.1" },
	"nodeVersion": "v26.15.1",
	"target": {
		"out": ".../out/vs",
		"manifest": ".../out/vs/land-test/manifest.json"
	},
	"manifest": {
		"schema": 1,
		"generator": "Rest Test::Stage",
		"roots": ["vs/base/test/common"],
		"moduleCount": 1
	},
	"selection": { "modules": null, "grep": null },
	"ok": true,
	"mochaVersion": "12.0.3",
	"nodeRuntime": {
		"source": "sidecar",
		"executable": ".../Element/SideCar/x86_64-pc-windows-msvc/NODE/24/node.exe",
		"version": "v24.24.0",
		"major": 24,
		"triple": "x86_64-pc-windows-msvc"
	},
	"applicability": {
		"schema": "land.test.applicability.v1",
		"profile": "land",
		"digest": "<sha256 of land.json>",
		"matched": 0
	},
	"totals": {
		"modules": 1,
		"passed": 2,
		"failed": 0,
		"pending": 0,
		"notApplicable": 0,
		"passedModules": 1,
		"pendingModules": 0,
		"failedModules": 0,
		"errorModules": 0,
		"missingModules": 0,
		"emptyModules": 0,
		"filteredModules": 0
	},
	"errors": [],
	"warnings": [],
	"modules": [
		{
			"module": "vs/base/test/common/strings.test",
			"layer": "common",
			"kind": "test",
			"state": "passed",
			"passed": 2,
			"failed": 0,
			"pending": 0,
			"durationMs": 3,
			"failures": []
		}
	]
}
```

- `totals.passed/failed/pending` count tests (failing hooks count in `failed`);
  `totals.modules` counts module entries; `totals.notApplicable` counts
  `not_applicable` modules; the remaining totals count module states.
- Module states: `passed`, `pending` (all selected tests skipped), `failed`,
  `error` (load/host error), `missing`, `empty` (no grep, zero tests),
  `filtered` (grep matched zero tests), `not_applicable` (mandatory `reason`).
- Failure entry:
  `{ type: "test"|"hook"|"load"|"missing"|"empty"|"error", title, message, stack? }`;
  stacks are truncated at 6000 characters.
- `mochaVersion` is present for the Node lane; `--include-tests` adds
  `tests: [{ title, state, durationMs }]` per module.
- `ok` is true only with no `errors`, no failing module state, and either at
  least one selected test or only `not_applicable` modules.
- `totals.notApplicableTests` counts individual failed tests classified by the
  applicability overlay; each affected module carries `notApplicableTests` and
  `notApplicableFailures: [{ ...failure, applicability: "not_applicable", ruleID, class, reason, evidence }]`.
  `applicability.matched` is the same total for the run (summed across shards).
- `nodeRuntime` records the Node executable/source/version that executed the
  lane. `shards: { count, index }` records the shard assignment; a merged
  `--jobs` report has `index: null` and manifest-ordered modules.
- Optional provenance from the additive build-time-import contract is surfaced
  without changing older manifests:
  `manifest.build { schema, program, artifact, certificate, digest, configDigest, planDigest? }`
  and per-module `provenance { sourceSHA256, outputSHA256, map? }` are preserved
  by the manifest reader; the Node report records
  `testRuntime { schema, digest, fixtures, packages, unavailable }` when
  `<Target>/test-runtime.json` exists (schema 1 fields stay authoritative;
  additive `digest`/per-fixture digests are tolerated).

## Self-tests

No Land build or staged tree is required; each test builds a temporary
`<tmp>/vs/land-test/manifest.json` plus tiny ESM fixture modules.

```powershell
node --test Script/Test/test
# or individually:
node --test Script/Test/test/manifest.test.mjs Script/Test/test/report.test.mjs
node --test Script/Test/test/runner.test.mjs
```

Coverage: schema-1 parse, tolerant schema-2/id/hosts/string entries, unknown
schema refusal, duplicate warning, id/layer helpers, `--out` resolution,
traversal refusal, upstream glob matching and eligibility reasons; report
totals/ok, Sky report adapter, browser/electron stubs, Node runtime gate, report
writer; applicability overlay matching/preservation/conditions/totals/provenance
against synthetic and report-backed fixtures (16 tests); newest SideCar runtime
resolution (numeric majors, Windows/POSIX layouts, explicit/no-SideCar
overrides); bounded `--jobs`/`--shard` merge, failure totals and usage errors;
Node-lane overlay integration, unknown-failure preservation and
malformed-profile degradation; browser harness write-if-changed staging;
end-to-end CLI for pass, pending/skip (`test.skip`, `this.skip()`), failing
test, failing hook, load error, missing compiled module, missing requested
module, grep match/no-match/regex literal, module filter
(single/comma/repeated/unknown), `not_applicable` (layer, explicit hosts,
upstream glob) and expected-empty, schema-2 manifest, empty module,
malformed/missing manifest, `--json -`, invalid grep/usage, browser/electron
exit 3.

## Integration points

- **Rest staging (`Element/Rest/.../Test/Stage`)**: keep writing
  `<out>/vs/land-test/manifest.json`. Current schema 1 is consumed as-is; if
  staging starts emitting `id`, explicit `hosts`, or a different schema number,
  bump `schema` to 2 (or tell the runner owner) so it is documented; the reader
  already tolerates those aliases. Keep module ids as `vs/<root>/...test`
  without `.js`.
- **Maintain caches / packaging**: copy `out/vs` (including `vs/land-test/`) to
  `Static/Application/vs` as before; the runner reads the manifest from either
  location. Pass `--variant <name>` so the report records the package identity;
  package name/version come from the nearest Land-owned `package.json` around
  the `vs` directory (fixtures and Land packages; the upstream `code-oss-dev`
  package Rest copies beside the compiled tree is skipped), falling back to the
  Land root.
- **Browser/WebView lane**: the existing Sky workbench harness
  (`Element/Sky/Source/Workbench/TestHarness`, staged as `vs/land-test`) emits
  one report per module. Collect those reports and call
  `adaptWorkbenchModuleReport(raw)` /
  `buildExternalLaneReport({lane:"browser", moduleReports, errors, ...})` from
  `Script/Test/lib/external.mjs`, then return `{exitCode, report}` from
  `lanes/browser.mjs`'s `runBrowserLane`. Until then the CLI exits 3 with a
  clear not-wired error. Do not add a competing browser harness here.
- **Electron-oracle lane**: the opt-in oracle driver is owner-local at
  `Element/Rest/Test/Upstream/ElectronOracle.mjs` (gate `LAND_ELECTRON_ORACLE`;
  commands `check`, `install`, `stage`, `run`, `diff`; its own
  `land.electron-oracle.report.v1` / `diff.v1` shapes). It is separate from this
  CLI. To expose the oracle through `run.mjs --lane electron`, wire
  `lanes/electron.mjs` `runElectronLane` to feed per-module host results into
  `buildExternalLaneReport` from `Script/Test/lib/external.mjs`; until then the
  lane exits 3 and does not launch Electron or duplicate the oracle.
- **CI/gates**: invoke
  `node Script/Test/run.mjs --lane node --out ... --json <path>`; gate on exit
  code and `report.ok`, and use `totals`/`modules` for the matrix. The report is
  stable JSON (2-space indented, trailing newline).
