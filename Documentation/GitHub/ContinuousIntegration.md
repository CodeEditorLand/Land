# Continuous Integration: validation gates

Land's validation gates are local, read-only `Maintain` commands. A gate never
regenerates artifacts: every check runs against the committed files, and
regeneration is a separate, reviewed action whose output is committed.

The checked-in `.github/workflows` files are:

| Workflow         | Purpose                                             |
| ---------------- | --------------------------------------------------- |
| `Auto.yml`       | Scheduled refresh of the recorded update timestamp. |
| `GitHub.yml`     | Auto-assign new issues and pull requests.           |
| `Dependabot.yml` | Dependency update configuration.                    |

No validation workflow is checked in; there is no `Gates.yml` and no `Script/CI`
orchestration script. Run the commands below directly from the Land root.

## Release channels

The checked-in workflows do not publish GitHub releases or upload release
assets. A release is a durable channel for one generated build profile: there
are **96** channels, one for each of the 48 base profiles and its 48 `-reactor`
variation, including the debug/development and `bundler-preparation` profiles.
The release tag is the exact profile name and the title is `Land - <profile>`.
Releases are published with zero assets; built binaries and application assets
are attached later to the same release. Release names are not date-based or
version-based, and a new build does not create a new release. Asset attachment
is outside the validation-gate surface: it is a separate step after building and
signing, and `Maintain` performs no network upload. The former aggregate release
channels are retired. See [ReleaseChannels.md][ReleaseChannelsDoc].

## Validation commands

| Step                               | Command                                                                        | Fails when                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                               |
| ---------------------------------- | ------------------------------------------------------------------------------ | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Static validation registry         | `cargo run -q --locked -p Maintain -- Validate`                                | Any validator reports an `Error` row. Warnings stay advisory.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                            |
| Shared-framework ratchet           | `cargo run -q --locked -p Maintain -- Validate --Only shared-framework --JSON` | Any shared-framework hard-rule finding or any production ratchet count above its removal-only baseline.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                  |
| Strict validation (opt-in)         | `cargo run -q --locked -p Maintain -- Validate --Strict`                       | Any error **or warning** row.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                            |
| Shared-model gates                 | `cargo run -q --locked -p Maintain -- Gate`                                    | Any gate outcome fails. `Gate::Fn()` runs the shared-model rows (including `ImplementationStateCheck`, `Services_Parity`, `FixtureEnvironment`, `MountainSourceGeneratedCheck`, `MountainEffectClaimsCheck`, `TrackModelCheck`, the `Generation*` checks, `TypeScriptValidity`, `DTOParity`, `TemplateCheck`, `ProfileMatrixCheck`, `KnowledgeDCE*`, `ContributionGraphCheck`, `BuildEnvReadCheck` and `VerificationMatrixCheck`) and appends every `Registry::Derivation_Gates()` row (`FeatureMatrixCheck`, `FeatureCoreCheck`, `ConformanceGate`, `FeatureConformanceGate`, `ReactorDescriptorsCheck`, `TestBuildContractCheck`, `LanguageAssociationsGate`, `AssetTablesGate`, `CommandWireCheck`, `DecisionPolicyCheck`, `StateAuthorityCheck`, `BuildIntegralityCheck`, `OwnershipMapCheck`, `BuildOrderCheck`, `WorkspaceTopologyCheck`, `ValidationHarnessCheck`, which runs the whole `Validate` registry non-strict, and `PerformanceBudgetCheck`); the CLI adds the shell decisions and `MaintainBoundary`/`ElementBoundary`. |
| Rest fact snapshot freshness       | `cargo run -q --locked -p Maintain -- Facts --Check`                           | `Element/Rest/Generated/Fact` is stale against the Editor sources: missing or invalid `manifest.json`, a table or side-pass input digest mismatch, an upstream commit mismatch, or a row's `SourceSHA256` no longer matches the current source. Read-only; names the exact regeneration instruction.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                     |
| Knowledge-DCE freshness            | `cargo run -q --locked -p Maintain -- KnowledgeDCE --Check`                    | Any invariant fails or the committed Plan, Certificate, State or generated `RouteDispatch.ts` is stale.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                  |
| Fact-derived keys freshness        | `cargo run -q --locked -p Maintain -- FactKeys --Check`                        | `Element/Mountain/Configuration/Generated/Fact/Keys.rs` or `Keys.certificate.json` differs from a fresh derivation.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                      |
| Static service graph               | `cargo run -q --locked -p Maintain -- ServiceGraph`                            | Any error-severity finding (`di-unresolved-registration`, ...). Warnings are advisory and exit 0.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                        |
| Provenance freshness               | `cargo run -q --locked -p Maintain -- Provenance --Check`                      | Any finding: `Target/Knowledge.redb#DerivedProvenanceLedger` metadata, certificate links, generated-file headers or any recorded input/output SHA-256 is stale. Each finding prints its regeneration command.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                            |
| Feature matrix freshness           | `cargo run -q --locked -p Maintain -- FeatureMatrix --Check`                   | `.config/land/generated/feature-matrix/Certificate.json` is stale or missing.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                            |
| Contribution graph freshness       | `cargo run -q --locked -p Maintain -- ContributionGraph Check`                 | The VS Code contribution graph projections, typed `Derived::ContributionGraphReport` rows or certificate are stale or an invariant fails. Read-only; `ContributionGraph Emit` is the writer.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                             |
| Tauri surface verification         | `cargo run -q --locked -p Maintain -- Tools TauriSurface Verify`               | ACL, CSP, MIME rows, command registry or the surface certificate disagree.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                               |
| Tauri surface generation freshness | `cargo run -q --locked -p Maintain -- Tools TauriSurface Generate --Check`     | A generated surface artifact would change (write-if-changed check; writes nothing).                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                      |
| Tauri scripts                      | `cargo run -q --locked -p Maintain -- Tools TauriScripts`                      | Embedded-script tracking, placeholders or OXC parse checks fail.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                         |
| Tauri global API                   | `cargo run -q --locked -p Maintain -- Tools TauriGlobalAPI`                    | The lazy global API policy is violated.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                  |
| Tauri patch boundary               | `cargo run -q --locked -p Maintain -- Tools TauriPatchBoundary`                | The vendored Tauri/Tao/Wry/plugin patch registry or helper wiring drifts.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                |
| Build configuration                | `cargo run -q --locked -p Maintain -- Tools BuildConfig`                       | Cargo config/profile invariants or the single Tauri `beforeBuildCommand` owner are violated.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                             |
| Coverage matrix                    | `cargo run -q --locked -p Maintain -- Tools CoverageMatrix`                    | Derived VS Code API coverage-matrix tables differ from section 1.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                        |

Run the specific freshness and tooling gates before the aggregate `Validate` and
`Gate` steps so a stale artifact fails with its exact regeneration command
instead of a summary line.

`Maintain Validate` runs every validator registered in
`crate::Registry::Validators()`
(`Element/Maintain/Configuration/Source/Registry.rs`) in registry order;
`Validate::Registry::All()` projects that single table, so this document does
not keep a second name list. The `facts` validator is the read-only
fact-snapshot freshness gate; it never writes facts and never invokes the
regeneration prelude. `oxc-facade` is the shared OXC Syntactic facade guard.

`bundle-dce` skips cleanly without a built bundle. `nls` reports an info skip
when no compiled Rest bundle exists, so the standalone `Tools NLS` command is
not run as a validation step (it exits 1 when no output directory exists).

Generated artifact and build-output size budgets are owned by `Ownership::Size`
and run inside the `ownership` validator and the `OwnershipMapCheck` gate:
`Ownership --Check`, `Maintain Validate` and `Maintain Gate` fail on a missing
ratchet baseline, an unexplained relative regression beyond the category
tolerance (5% generated Rust/TS tables, 10% manifests/bundles/packages, 15%
databases and shared cache outputs), or an invalid/expired
`Ownership::Size::Allowance::Allowances` row. The measured inventory is derived
from the ownership map, workspace topology, bundle directories, build size
parts, the knowledge store and the shared cache root; there is no
hand-maintained artifact or cache list. The ratchet baseline is a typed Rust
projection at `Element/Maintain/Configuration/Ownership/SizeBaseline.rs`; accept
it explicitly after regeneration/compaction (and on a built tree for
bundle/package/database/cache entries) with
`cargo run -q --locked -p Maintain -- Ownership --AcceptSizeBaseline`. Normal
`Ownership` emit and `Machine::Emit` never accept a baseline.

`shared-framework` combines hard rules (the legacy data-folder literal is not
reintroduced, `PartZIndex` stays disabled, generated artifacts carry no
placeholders, authored JSON manifests parse strictly, no Substrate→Element
dependency) with 17 production ratchets: `lock_unwrap`, `ignored_io_write`,
`empty_object_fallback`, `reqwest_client_new`, `chars_next_unwrap`,
`to_string_pretty_fallback`, `hex_outside_hosted`, `local_record_escape_codec`,
`local_wildcard_backtracking`, `direct_fs_write`, `raw_regex_compile`,
`ambient_clock`, `epoch_conversion`, `default_hasher`, `local_atomic_write`,
`raw_ts_clock` and `raw_ts_timer`. The baseline at
`Element/Maintain/Configuration/Validate/Baseline/shared-framework.json` is
removal-only: a count above its allowance is an Error, a rule missing from the
baseline is an Error in check mode, and `--UpdateBaseline` refuses to raise a
count or add an unmeasured allowance (it only locks in reductions or seeds a
missing baseline). See [`Validate.md`][MaintainValidateDoc] for the rule table,
scan scope and allowlists.

## Tests

```bash
cargo build --locked -p Maintain

cargo test --locked -p Maintain --no-fail-fast \
  --test Validate --test FactKeys --test ServiceGraph --test KnowledgeDCE \
  --test Deriver --test DerivationStatic --test FeatureMatrix
```

`--no-fail-fast` runs every listed target and reports all failures. The test
targets cover the Rust ports of the validation harness, fact-derived keys,
service graph, knowledge-DCE machine, the shared derivation machine and catalog,
the static derivation catalog scan, and the feature matrix.

`--test Gate` runs the gate negative controls (synthetic generation-check views,
mutated profile invariants, the absent effect-claims fact) and is safe to run
alongside `Maintain Gate`; the aggregate `Gate::Fn` run itself is the
`Maintain Gate` step.

## Post-check cleanliness guard

When you want to prove a validation run changed nothing, run:

```bash
git status --porcelain --ignore-submodules=none --untracked-files=all
git submodule foreach --recursive --quiet \
  'test -z "$(git status --porcelain)" || { echo "DIRTY $displaypath"; exit 1; }'
```

`.gitmodules` sets `ignore = all`, so `--ignore-submodules=none` is required for
a dirty submodule or a moved gitlink to appear in root status; the recursive
`foreach` checks every nested submodule. `Target/` is ignored, so build output
does not trip it; a rewritten generated artifact, an auto-regenerated fact table
or a new file does. This is what keeps auto-regeneration (for example a
derivation prelude invoking `Rest.exe Fact`) from silently masking stale
committed artifacts.

## pnpm entry points

The root `package.json` exposes the same entry points for pnpm users: `Gate`,
`Validate`, `Validate:Strict`, `Validate:Self`, `FactsCheck`,
`KnowledgeDCECheck`, `FactKeysCheck`, `ServiceGraphCheck`, `ProvenanceCheck`,
`FeatureMatrixCheck`, `ContributionGraphCheck`, `Generate:ContributionGraph`,
`Generate:Facts`, `Verify:TauriSurface`, `Generate:TauriSurface`,
`Verify:TauriScripts`, `Verify:TauriGlobalAPI`, `Verify:TauriPatchBoundary`,
`Verify:BuildConfig`, `MatrixCheck`, `Clean` and `Derive:Self`.

## When a generator or source changes intentionally

Regenerate locally, review the diff, and commit the artifacts.

| Artifact                                                                                | Regenerate with                                                                                                                                                                                                                                                                        |
| --------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Knowledge-DCE Plan/Certificate/State and `RouteDispatch.ts`                             | `cargo run -q -p Maintain -- KnowledgeDCE`                                                                                                                                                                                                                                             |
| Fact-derived key tables and certificate                                                 | `cargo run -q -p Maintain -- FactKeys`                                                                                                                                                                                                                                                 |
| Feature-matrix certificate                                                              | `cargo run -q -p Maintain -- FeatureMatrix`                                                                                                                                                                                                                                            |
| Contribution graph projections, `Derived::ContributionGraphReport` rows and certificate | `cargo run -q -p Maintain -- ContributionGraph Emit`                                                                                                                                                                                                                                   |
| Generated-artifact provenance manifest                                                  | `cargo run -q -p Maintain -- Provenance`                                                                                                                                                                                                                                               |
| Shared-framework ratchet baseline                                                       | `cargo run -q -p Maintain -- Validate --Only shared-framework --UpdateBaseline` (removal-only; review the diff before keeping it)                                                                                                                                                      |
| Tauri surface (ACL, CSP, MIME, certificate)                                             | `cargo run -q -p Maintain -- Tools TauriSurface Generate`                                                                                                                                                                                                                              |
| Rest fact tables                                                                        | `cargo run -q -p Maintain -- Facts` (builds nothing itself: it invokes the existing `Rest.exe Fact` generator from `Element/Rest`, so `cargo build -p Rest --bin Rest` first). `LAND_REST_BIN` overrides the binary path; `LAND_FACTS_MODE=auto\|check\|off` selects the prelude mode. |

Then rerun the gates and confirm the working tree contains only the intended
regeneration before committing.

## Deferred checks

- **Validation workflow.** A checked-in CI workflow for the validation gates is
  not present; the commands above are the canonical local surface.
- **Linux and macOS runners.** Add a matrix only after Maintain's vendored
  closure builds there; Windows is the primary Land build host.
- **Full `cargo test -p Maintain`.** The named targets above are the current
  validation-test set. `--lib` (Tools unit tests) and the remaining integration
  targets (Knowledge, Repository, Codegen, ...) are candidates once the full
  suite is green.
- **Upstream VS Code lanes.** `pnpm Test:Upstream*` (`Script/Test/run.mjs`)
  needs a compiled `out/vs` tree or a staged package; it is not a pre-build
  gate.
- **Bundle DCE budget.**
  `Maintain Validate --Only bundle-dce --Dir <dir> --MaxTotalBytes <n> --MaxFileBytes <n> --Require --Production`
  needs a real built bundle.
- **Formatting, type-check and pnpm workspace tests.** `FormatCheck`,
  `TypeCheck`, `Test` and the turbo tasks need `pnpm install` and a much larger
  TS/Node toolchain; they are outside the validation-gate surface.
- **NLS and cache cleanup.** `Maintain Tools NLS` needs a compiled Rest bundle
  (the `nls` validator reports an info skip without one); `Maintain Clean` (the
  only cache-cleanup CLI: `Incremental`, `Temp`, `Cache` or `All`, dry run by
  default, `--Apply` to delete) is a cache utility, not a gate.
- **Codegen check verb.** `Maintain Codegen --Check` is not wired as a
  standalone step yet; add it to the freshness steps once its contract is
  verified. (`Maintain Facts --Check` is wired above.)
- **Tauri/Mountain builds, packaging and signing.** Not part of the validation
  surface; they need the full desktop toolchain and signing material.

## Related documents

- [BuildPipeline.md][BuildPipelineDoc] - build stages and artifact layout
- [ReleaseChannels.md][ReleaseChannelsDoc] - GitHub release channels, tags and
  asset attachment
- [Derivation.md][DerivationDoc] - shared derivation engine and domain catalog
- [CLI.md][CLIDoc] - Maintain verb and flag conventions
- [`Element/Maintain/Documentation/Rust/Validate.md`][MaintainValidateDoc] - the
  Rust validation harness, its validators and update modes

---

## Reference Links 🔗

[Air]:
	https://github.com/CodeEditorLand/Air/blob/Current/Documentation/GitHub/README.md
[Cache]:
	https://github.com/CodeEditorLand/Cache/blob/Current/Documentation/GitHub/README.md
[Cocoon]:
	https://github.com/CodeEditorLand/Cocoon/blob/Current/Documentation/GitHub/README.md
[Common]:
	https://github.com/CodeEditorLand/Common/blob/Current/Documentation/GitHub/README.md
[Echo]:
	https://github.com/CodeEditorLand/Echo/blob/Current/Documentation/GitHub/README.md
[Editor]: https://github.com/DependencyCodeEditorLand/Editor
[Exchange]:
	https://github.com/CodeEditorLand/Exchange/blob/Current/Documentation/GitHub/README.md
[Grove]:
	https://github.com/CodeEditorLand/Grove/blob/Current/Documentation/GitHub/README.md
[Land]: https://github.com/CodeEditorLand/Land
[Maintain]:
	https://github.com/CodeEditorLand/Maintain/blob/Current/Documentation/GitHub/README.md
[Mist]:
	https://github.com/CodeEditorLand/Mist/blob/Current/Documentation/GitHub/README.md
[Mountain]:
	https://github.com/CodeEditorLand/Mountain/blob/Current/Documentation/GitHub/README.md
[Rest]:
	https://github.com/CodeEditorLand/Rest/blob/Current/Documentation/GitHub/README.md
[SideCar]:
	https://github.com/CodeEditorLand/SideCar/blob/Current/Documentation/GitHub/README.md
[Sky]:
	https://github.com/CodeEditorLand/Sky/blob/Current/Documentation/GitHub/README.md
[Vine]:
	https://github.com/CodeEditorLand/Vine/blob/Current/Documentation/GitHub/README.md
[Water]: https://github.com/CodeEditorLand/Water
[Wind]:
	https://github.com/CodeEditorLand/Wind/blob/Current/Documentation/GitHub/README.md
[Worker]:
	https://github.com/CodeEditorLand/Worker/blob/Current/Documentation/GitHub/README.md
[BuildPipelineDoc]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/BuildPipeline.md
[CLIDoc]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/CLI.md
[DerivationDoc]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/Derivation.md
[MaintainValidateDoc]:
	https://github.com/CodeEditorLand/Maintain/blob/Current/Documentation/Rust/Validate.md
[ReleaseChannelsDoc]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/ReleaseChannels.md
