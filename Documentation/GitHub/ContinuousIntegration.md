# Continuous Integration: validation gates

`.github/workflows/Gates.yml` is Land's validation workflow. It builds the Rust
`Maintain` binary from a full recursive checkout, runs the Maintain derivation
and validation test targets, then runs the canonical validation, freshness,
provenance and Tauri tooling gates against the committed tree.

The workflow is a **drift gate**: it never regenerates artifacts. Every check
runs against the committed files, and the final step fails when a check rewrote
a tracked or untracked file. Regeneration is a local, reviewed action whose
output is committed.

## Triggers and concurrency

| Trigger             | Behaviour                                                                              |
| ------------------- | -------------------------------------------------------------------------------------- |
| `pull_request`      | Every pull request runs the full job.                                                  |
| `push` to `Current` | Every push to the default branch runs the full job.                                    |
| `workflow_dispatch` | Manual run. The boolean `strict` input additionally runs `Maintain Validate --Strict`. |

`concurrency` keeps one run per workflow and ref and cancels an in-progress run
when a newer commit arrives for the same ref. Permissions are `contents: read`
only; the workflow pushes nothing and needs no write scopes.

`Validate --Strict` also runs on every event when the repository variable
`LAND_CI_STRICT` is set to `true` (Settings -> Secrets and variables -> Actions
-> Variables). Once the tracked warnings listed under
[Pre-enable blockers](#pre-enable-blockers) are retired, remove the `if:`
condition from the strict step so strict validation is unconditional.

## Runner, checkout and secrets

The job runs on `windows-latest` with `timeout-minutes: 180`. Windows is the
primary Land build host and the target pinned in `.cargo/config.toml`
(`x86_64-pc-windows-msvc`, `linker = "rust-lld"`). Linux and macOS runners are
not wired yet because Maintain's vendored build closure has not been verified
there.

The checkout is recursive because the workspace references vendored crates under
`Dependency/` (`Tauri`, `Rolldown`, `tsrs`, `rowan`, `napi-rs`, ...), the 17
Elements under `Element/`, and the Editor sources read by validation. Root and
nested `.gitmodules` use `ssh://git@github.com/...` URLs; the first step
rewrites those to HTTPS so a GitHub-hosted runner can fetch them without an SSH
key:

```yaml
git config --global --add url."https://github.com/".insteadOf
"ssh://git@github.com/" git config --global --add
url."https://github.com/".insteadOf "git@github.com:"
```

| Secret / variable           | Required                         | Purpose                                                                                                                                                                                                       |
| --------------------------- | -------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `GITHUB_TOKEN`              | automatic                        | Read-only checkout of `Land`; fallback token for submodules.                                                                                                                                                  |
| `LAND_SUBMODULES_TOKEN`     | only when a submodule is private | PAT (or GitHub App token) with `contents: read` on the `CodeEditorLand`, `DependencyCodeEditorLand` and `DocumentationCodeEditorLand` repositories. Public submodules clone with the fallback `GITHUB_TOKEN`. |
| `LAND_CI_STRICT` (variable) | no                               | Set to `true` to run `Validate --Strict` on every event.                                                                                                                                                      |

No self-hosted runner labels and no other secrets are needed. The runner needs
network access to `github.com` and `crates.io` (and the Rust toolchain
download). Checkout uses `fetch-depth: 1`, `persist-credentials: false` and
`submodules: recursive`.

After checkout, the step **Verify submodules are checked out at their recorded
gitlinks** runs `git submodule status --recursive` and fails on any `+`, `-` or
`U` prefix: a missing, uninitialised or mismatched submodule is a checkout
error, not a warning. This checks checkout integrity only; it cannot prove that
the recorded gitlink is the commit the team intended (see the gitlink blocker
below). In a fresh recursive checkout every submodule sits at its recorded
(possibly stale) gitlink, so this step passes even when pins lag upstream.

A second, **advisory** step, _Submodule pin freshness against upstream branch
tips_, runs only on `push` to `Current` and `workflow_dispatch` (never as a
required pull-request check) with `continue-on-error: true`. For every
branch-tracked submodule it compares the checked-out pin with
`git ls-remote origin refs/heads/<branch>` (no fetch, no writes) and prints
`STALE <path> pin=... tip=... branch=...` or `UNKNOWN ...` rows. It exits
non-zero when any row is stale or the tip cannot be read, which the workflow
turns into an advisory warning while the pins are being consolidated. It is
network-dependent and slower than the checkout check (one `ls-remote` per
branch-tracked submodule). `Maintain Repository Status` is informational and
does not compare gitlinks; `Repository Pin` and `Repository Advance` mutate the
tree and are never wired into CI.

## Toolchain, Node and caching

`rust-toolchain.toml` selects the floating `nightly` channel with `rustfmt`,
`clippy`, `rust-src`, `rust-analyzer`, `miri`, `llvm-tools`, `rust-docs` and the
listed targets. The job runs `rustup show`, `rustc --version` and
`cargo --version` so the active toolchain is visible in the log. Pinning a dated
nightly is recommended for reproducible CI; it is a follow-up because the
toolchain file is shared.

Node comes from `.nvmrc` through `actions/setup-node@v4`. The job runs
`node --test Script/Test/test` (the `Test:Upstream:Self` package script): the
Node self-tests for the test runner toolkit and the Tauri IPC transport harness.
These are the only JS checks in CI; the static Tauri checks are Rust.

Two `actions/cache@v4` entries are restored before the toolchain step:

| Cache                               | Paths                                                       | Key                                                                                |
| ----------------------------------- | ----------------------------------------------------------- | ---------------------------------------------------------------------------------- |
| Rust toolchains and Cargo downloads | `~/.cargo/registry`, `~/.cargo/git`, `~/.rustup/toolchains` | `runner.os` + hash of `Cargo.lock` and `rust-toolchain.toml`                       |
| Cargo build tree                    | `Target`                                                    | `runner.os` + hash of `Cargo.lock`, `rust-toolchain.toml` and `.cargo/config.toml` |

The job sets `CARGO_INCREMENTAL=0`, `CARGO_TERM_COLOR=always` and
`RUST_BACKTRACE=1`. Cargo commands use `--locked` so a stale `Cargo.lock` fails
instead of being silently rewritten.

## Commands run by the job

All commands run from the Land root. `cargo run -q --locked -p Maintain --`
reuses the binary built by the first step. The gates are read-only by contract
and the final cleanliness guard enforces that.

### Build and tests

| Step         | Command                                                                                                                                                                              |
| ------------ | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| Build        | `cargo build --locked -p Maintain`                                                                                                                                                   |
| Test targets | `cargo test --locked -p Maintain --no-fail-fast --test Validate --test FactKeys --test ServiceGraph --test KnowledgeDCE --test Deriver --test DerivationStatic --test FeatureMatrix` |

`--no-fail-fast` runs every listed target and reports all failures. The test
targets cover the Rust ports of the validation harness, fact-derived keys,
service graph, knowledge-DCE machine, the shared derivation machine and catalog,
the static derivation catalog scan, and the feature matrix.

`--test Gate` is deliberately not in CI yet: `Gate_Checks_All_Pass` asserts that
every outcome in `Gate::Fn()` passed, so it is red for the same stale artifacts
as the `Maintain Gate` step below and adds no signal while the blockers stand.
Add it back once the gate is green.

### Gates

| Step                               | Command                                                                    | Fails when                                                                                                                                                                                                                                                                                                                                                                                                                                           |
| ---------------------------------- | -------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Static validation registry         | `cargo run -q --locked -p Maintain -- Validate`                            | Any validator reports an `Error` row. Warnings stay advisory.                                                                                                                                                                                                                                                                                                                                                                                        |
| Strict validation (opt-in)         | `cargo run -q --locked -p Maintain -- Validate --Strict`                   | Any error **or warning** row.                                                                                                                                                                                                                                                                                                                                                                                                                        |
| Shared-model gates                 | `cargo run -q --locked -p Maintain -- Gate`                                | Any gate outcome fails. Includes `ValidationHarnessCheck` (the whole `Validate` registry, non-strict), `KnowledgeDCEGate`, `ServiceGraphGate`, `FeatureMatrixCheck`, `ContributionGraphCheck`, `BuildEnvReadCheck`, `GenerationProvenanceFreshnessCheck`, `ProfileMatrixCheck`, `TemplateCheck`, `DTOParity`, `TypeScriptValidity`, `MountainSourceGeneratedCheck`, `MountainEffectClaimsCheck`, `TrackModelCheck`, and the derivation catalog rows. |
| Rest fact snapshot freshness       | `cargo run -q --locked -p Maintain -- Facts --Check`                       | `Element/Rest/Generated/Fact` is stale against the Editor sources: missing or invalid `manifest.json`, a table or side-pass input digest mismatch, an upstream commit mismatch, or a row's `SourceSHA256` no longer matches the current source. Read-only; names the exact regeneration instruction.                                                                                                                                                 |
| Knowledge-DCE freshness            | `cargo run -q --locked -p Maintain -- KnowledgeDCE --Check`                | Any invariant fails or the committed Plan, Certificate, State or generated `RouteDispatch.ts` is stale.                                                                                                                                                                                                                                                                                                                                              |
| Fact-derived keys freshness        | `cargo run -q --locked -p Maintain -- FactKeys --Check`                    | `Element/Mountain/Configuration/Generated/Fact/Keys.rs` or `Keys.certificate.json` differs from a fresh derivation.                                                                                                                                                                                                                                                                                                                                  |
| Static service graph               | `cargo run -q --locked -p Maintain -- ServiceGraph`                        | Any error-severity finding (`di-unresolved-registration`, ...). Warnings are advisory and exit 0.                                                                                                                                                                                                                                                                                                                                                    |
| Provenance freshness               | `cargo run -q --locked -p Maintain -- Provenance --Check`                  | Any finding: `Element/Maintain/Model/Provenance.json` metadata, certificate links, generated-file headers or any recorded input/output SHA-256 is stale. Each finding prints its regeneration command.                                                                                                                                                                                                                                               |
| Feature matrix freshness           | `cargo run -q --locked -p Maintain -- FeatureMatrix --Check`               | `.config/land/generated/feature-matrix/{FeatureMatrix.json,Certificate.json}` is stale or missing.                                                                                                                                                                                                                                                                                                                                                   |
| Contribution graph freshness       | `cargo run -q --locked -p Maintain -- ContributionGraph Check`             | The VS Code contribution graph projections, report or certificate are stale or an invariant fails. Read-only; `ContributionGraph Emit` is the writer.                                                                                                                                                                                                                                                                                                |
| Tauri surface verification         | `cargo run -q --locked -p Maintain -- Tools TauriSurface Verify`           | ACL, CSP, MIME rows, command registry or the surface certificate disagree.                                                                                                                                                                                                                                                                                                                                                                           |
| Tauri surface generation freshness | `cargo run -q --locked -p Maintain -- Tools TauriSurface Generate --Check` | A generated surface artifact would change (write-if-changed check; writes nothing).                                                                                                                                                                                                                                                                                                                                                                  |
| Tauri scripts                      | `cargo run -q --locked -p Maintain -- Tools TauriScripts`                  | Embedded-script tracking, placeholders or OXC parse checks fail.                                                                                                                                                                                                                                                                                                                                                                                     |
| Tauri global API                   | `cargo run -q --locked -p Maintain -- Tools TauriGlobalAPI`                | The lazy global API policy is violated.                                                                                                                                                                                                                                                                                                                                                                                                              |
| Tauri patch boundary               | `cargo run -q --locked -p Maintain -- Tools TauriPatchBoundary`            | The vendored Tauri/Tao/Wry/plugin patch registry or helper wiring drifts.                                                                                                                                                                                                                                                                                                                                                                            |
| Build configuration                | `cargo run -q --locked -p Maintain -- Tools BuildConfig`                   | Cargo config/profile invariants or the single Tauri `beforeBuildCommand` owner are violated.                                                                                                                                                                                                                                                                                                                                                         |
| Coverage matrix                    | `cargo run -q --locked -p Maintain -- Tools CoverageMatrix`                | Derived VS Code API coverage-matrix tables differ from section 1.                                                                                                                                                                                                                                                                                                                                                                                    |

The steps run in the table's logical order: build and tests first, then the
specific freshness and tooling gates (facts, fact-keys, knowledge-DCE, service
graph, provenance, feature matrix, contribution graph, Tauri tools), then the
aggregate `Validate` step (and `--Strict` when enabled), then `Gate`, then the
cleanliness guard. Specific gates run before the aggregates so a stale artifact
fails with its exact regeneration command instead of a summary line.

`Maintain Validate` runs every registered validator in order: `profiles`,
`golden`, `defines`, `tauri-config`, `dto-contracts`, `runtime-ts`, `fact-keys`,
`facts`, `knowledge-dce`, `shared-framework`, `bundle-dce`, `derivations`,
`provenance`, `tauri-surface`, `tauri-scripts`, `tauri-global-api`,
`tauri-patch-boundary`, `build-config`, `nls`, `coverage-matrix`,
`service-graph` and `oxc-facade`. The `facts` validator is the read-only
fact-snapshot freshness gate; it never writes facts and never invokes the
regeneration prelude. `oxc-facade` is the shared OXC Syntactic facade guard.

`bundle-dce` skips cleanly without a built bundle. `nls` reports an info skip
when no compiled Rest bundle exists, so the standalone `Tools NLS` command is
not run in CI (it exits 1 when no output directory exists).

### Post-check cleanliness guard

The final step runs:

```bash
git status --porcelain --ignore-submodules=none --untracked-files=all
git submodule foreach --recursive --quiet \
  'test -z "$(git status --porcelain)" || { echo "DIRTY $displaypath"; exit 1; }'
```

and fails when the root status is non-empty or any submodule working tree is
dirty. `.gitmodules` sets `ignore = all`, so `--ignore-submodules=none` is
required for a dirty submodule or a moved gitlink to appear in root status; the
recursive `foreach` checks every nested submodule. `Target/` is ignored, so
build output does not trip it; a rewritten generated artifact, an
auto-regenerated fact table or a new file does. This is what keeps
auto-regeneration (for example a derivation prelude invoking `Rest.exe Fact`)
from silently masking stale committed artifacts.

## Running the gates locally

The PowerShell script `Script/CI/Run-Gates.ps1` mirrors the workflow: it runs
the Node self-tests, builds `Maintain`, runs the same test targets, runs every
gate even when an earlier one fails, prints a per-gate summary, and exits
non-zero when any gate failed. Use `-SkipNode` when Node is not on `PATH`.

```powershell
# Full local run (build, tests and every gate; keeps going after a failure)
pwsh -NoProfile -File Script/CI/Run-Gates.ps1

# Strict: warnings fail (replaces the non-strict Validate step)
pwsh -NoProfile -File Script/CI/Run-Gates.ps1 -Strict

# Reuse an existing build and skip the tests
pwsh -NoProfile -File Script/CI/Run-Gates.ps1 -SkipBuild -SkipTests

# CI-style checkout and cleanliness checks (opt-in because a developer tree is
# normally dirty and submodules may legitimately be ahead of their gitlinks)
pwsh -NoProfile -File Script/CI/Run-Gates.ps1 -VerifySubmodules -VerifyClean
```

Individual commands can be run directly; they are read-only by contract (pass
`-VerifyClean` to the script to prove it on a clean tree):

```powershell
cargo run -q -p Maintain -- Validate
cargo run -q -p Maintain -- Validate --Strict
cargo run -q -p Maintain -- Gate
cargo run -q -p Maintain -- Facts --Check
cargo run -q -p Maintain -- KnowledgeDCE --Check
cargo run -q -p Maintain -- FactKeys --Check
cargo run -q -p Maintain -- ServiceGraph
cargo run -q -p Maintain -- Provenance --Check
cargo run -q -p Maintain -- FeatureMatrix --Check
cargo run -q -p Maintain -- ContributionGraph Check
cargo run -q -p Maintain -- Tools TauriSurface Verify
cargo run -q -p Maintain -- Tools TauriSurface Generate --Check
cargo run -q -p Maintain -- Tools TauriScripts
cargo run -q -p Maintain -- Tools TauriGlobalAPI
cargo run -q -p Maintain -- Tools TauriPatchBoundary
cargo run -q -p Maintain -- Tools BuildConfig
cargo run -q -p Maintain -- Tools CoverageMatrix
```

The root `package.json` exposes the same entry points for pnpm users: `Gate`,
`Validate`, `Validate:Strict`, `Validate:Self`, `FactsCheck`,
`KnowledgeDCECheck`, `FactKeysCheck`, `ServiceGraphCheck`, `ProvenanceCheck`,
`FeatureMatrixCheck`, `ContributionGraphCheck`, `Generate:ContributionGraph`,
`Generate:Facts`, `Verify:TauriSurface`, `Generate:TauriSurface`,
`Verify:TauriScripts`, `Verify:TauriGlobalAPI`, `Verify:TauriPatchBoundary`,
`Verify:BuildConfig`, `MatrixCheck` and `Derive:Self`.

### When a generator or source changes intentionally

Regenerate locally, review the diff, and commit the artifacts. CI does not run
these writers.

| Artifact                                                    | Regenerate with                                                                                                                                                                                                                                                                        |
| ----------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Knowledge-DCE Plan/Certificate/State and `RouteDispatch.ts` | `cargo run -q -p Maintain -- KnowledgeDCE`                                                                                                                                                                                                                                             |
| Fact-derived key tables and certificate                     | `cargo run -q -p Maintain -- FactKeys`                                                                                                                                                                                                                                                 |
| Feature matrix and certificate                              | `cargo run -q -p Maintain -- FeatureMatrix`                                                                                                                                                                                                                                            |
| Contribution graph projections, report and certificate      | `cargo run -q -p Maintain -- ContributionGraph Emit`                                                                                                                                                                                                                                   |
| Generated-artifact provenance manifest                      | `cargo run -q -p Maintain -- Provenance`                                                                                                                                                                                                                                               |
| Tauri surface (ACL, CSP, MIME, certificate)                 | `cargo run -q -p Maintain -- Tools TauriSurface Generate`                                                                                                                                                                                                                              |
| Rest fact tables                                            | `cargo run -q -p Maintain -- Facts` (builds nothing itself: it invokes the existing `Rest.exe Fact` generator from `Element/Rest`, so `cargo build -p Rest --bin Rest` first). `LAND_REST_BIN` overrides the binary path; `LAND_FACTS_MODE=auto\|check\|off` selects the prelude mode. |

Then rerun `pwsh -NoProfile -File Script/CI/Run-Gates.ps1 -SkipBuild` and
confirm the working tree contains only the intended regeneration before
committing.

## Pre-enable blockers

Snapshot: 2026-12-27, builds and tests were paused while the Rust validation
ports landed. The blockers below are expected to make the first CI run red; none
is suppressed in the workflow. Owners are listed in the integration matrix.

1. **Gitlinks pin old code.** Root `HEAD` records `Element` at an older commit
   than the checked-out Element, and Element records older commits for all 17
   Element submodules (local `git submodule status --recursive` shows `+` for
   Element and every Element submodule). A fresh recursive checkout therefore
   tests the recorded commits, not the current work. The submodule pointers must
   be committed bottom-up (`Element/*` -> `Element` -> root) before CI reflects
   the migration. Owner: `gitlink-consolidation-plan`.
2. **Rust ports are not yet compiled.** The new Maintain modules (`Validate`,
   `KnowledgeDCE`, `FactKeys`, `ServiceGraph`, `Tools`, `Provenance`,
   `FeatureMatrix`, `Facts`, `ContributionGraph`, the derivation domains and
   their tests) were authored with builds paused. The first CI run is their
   first real compile and test run; expect type and test fixes. Cargo runs with
   `--locked`, so any new dependency must already be reflected in `Cargo.lock`
   or the build fails instead of rewriting it. Owners: `migrate-*`,
   `shared-deriver-primitive`.
3. **Rest facts are stale.** Facts on disk lag the Editor HEAD and may lack the
   fact manifest/source digests the new snapshot check expects.
   `Maintain Facts --Check` and the `facts` validator inside `Maintain Validate`
   fail on the stale snapshot. `di-unresolved-registration` for
   `IModelRouterIconService` in the stale `services.json` fails
   `Maintain ServiceGraph`, the `service-graph` validator inside
   `Maintain Validate`, and `ServiceGraphGate` inside `Maintain Gate`.
   `Maintain KnowledgeDCE --Check` also fails its `service-graph-health`
   invariant until the facts and the knowledge-DCE artifacts are refreshed.
   Refresh locally with the rebuilt Rest generator (`Maintain Facts` or
   `Rest.exe Fact`), then commit the fact tree and the dependent certificates.
   Owners: `rest-fact-regeneration`, `facts-auto-regeneration`.
4. **Knowledge-DCE artifacts are stale.** The services stage key moved to the
   Rust formula and the committed Plan/Certificate/State predate the rebuilt
   generator. `KnowledgeDCE --Check`, `Gate`'s `KnowledgeDCEGate`, the
   `knowledge-dce` and `derivations` validators and some test targets
   (`Validate`, `KnowledgeDCE`, ...) can stay red until `Maintain KnowledgeDCE`
   regenerates them with the rebuilt binary. Owner:
   `migrate-knowledge-dce-rust`.
5. **Feature-matrix artifacts are not committed.**
   `Maintain FeatureMatrix --Check` fails until
   `.config/land/generated/feature-matrix/` is materialized with
   `Maintain FeatureMatrix`; `Provenance --Check` also expects them. Owner:
   `integration-conductor` / `shared-deriver-primitive`.
6. **Provenance manifest is not fresh.** `Maintain Provenance --Check` and the
   `GenerationProvenanceFreshnessCheck` row in `Gate` fail until the manifest is
   generated with the rebuilt binary after the FeatureMatrix, ContributionGraph
   and KnowledgeDCE outputs exist. Owner: `generated-provenance-gate`.
7. **Profile matrix mismatches.** `Gate`'s `ProfileMatrixCheck` has 12 known
   mismatches being reconciled. Owner: `profile-matrix-reconcile`.
8. **Tracked warnings keep `--Strict` red.** `Maintain Validate` has 6 tracked
   `runtime-ts` warnings (5 debug-host `Script::Bind` call sites in
   `WebKitServer/HandleConnection.rs` and `DebugREPL/Forms/{Eval,UI}.rs`, plus
   `Element/Rest/package.json`'s runtime `typescript` dependency). The static
   service graph adds advisory warnings (41 at the last read-only baseline).
   Non-strict `Validate` passes with them; `Validate --Strict` fails until they
   are retired.
9. **Gitlink pin freshness is advisory, not a gate.** There is no landed
   read-only Maintain drift verb: `Repository Status` only prints changed paths
   and initialised-submodule state, while `Repository Pin` and
   `Repository Advance` mutate the index/repositories and must never run in CI.
   The workflow keeps the `git submodule status --recursive` checkout-integrity
   step and adds the non-PR advisory `git ls-remote` pin-freshness step above.
   At the 18:56 snapshot there were 24 drifted gitlinks (17 `Element/*`,
   `Element` itself, the Tauri aggregate, four Tauri forks and the Editor); all
   pins were ancestors of their submodule HEADs. The advisory step will report
   `STALE` rows until the pins are consolidated and a lockstep pin policy is
   adopted, so it must stay `continue-on-error` and out of required PR checks.
   Owner: `gitlink-consolidation-plan`.
10. **Contribution-graph artifacts may be missing or stale.**
    `Maintain ContributionGraph Check` and `Gate`'s `ContributionGraphCheck` row
    fail until the projections, report and certificate are emitted with
    `Maintain ContributionGraph Emit` and committed. Owner:
    `integration-conductor` / `vscode-contribution-deriver`. The new
    `oxc-facade` validator is part of `Maintain Validate`; its current status
    has not been observed because builds are paused.

## Deferred checks

- **Linux and macOS runners.** Add a matrix only after Maintain's vendored
  closure builds there; the Windows job is the primary signal.
- **Full `cargo test -p Maintain`.** The workflow runs the seven named targets
  above. `--lib` (Tools unit tests), `--test Gate` and the remaining integration
  targets (Knowledge, Repository, Codegen, ...) are candidates once the first
  full build is green.
- **Upstream VS Code lanes.** `pnpm Test:Upstream*` (`Script/Test/run.mjs`)
  needs a compiled `out/vs` tree or a staged package; it is not a pre-build
  gate.
- **Bundle DCE budget.**
  `Maintain Validate --Only bundle-dce --Dir <dir> --MaxTotalBytes <n> --MaxFileBytes <n> --Require --Production`
  needs a real built bundle; CI has none.
- **Formatting, type-check and pnpm workspace tests.** `FormatCheck`,
  `TypeCheck`, `Test` and the turbo tasks need `pnpm install` and a much larger
  TS/Node toolchain; they are outside the validation-gate job.
- **NLS and pruning tools.** `Maintain Tools NLS` needs a compiled Rest bundle
  (the `nls` validator reports an info skip without one); `Maintain Clean`
  (canonical target cache cleanup: `Incremental`, `Temp`, `Cache` or `All`, dry
  run by default, `--Apply` to delete) and its compatibility entry point
  `Maintain Tools PruneIncremental` are cache utilities, not gates.
- **Codegen check verb.** `Maintain Codegen --Check` is not wired as a
  standalone step yet; add it to the freshness steps once its contract is
  verified. (`Maintain Facts --Check` is wired above.)
- **Tauri/Mountain builds, packaging and signing.** Not part of the validation
  workflow; they need the full desktop toolchain and release secrets.

## Related documents

- [BuildPipeline.md](BuildPipeline.md) - build stages and artifact layout
- [Derivation.md](Derivation.md) - shared derivation engine and domain catalog
- [CLI.md](CLI.md) - Maintain verb and flag conventions
- [`Element/Maintain/Documentation/Rust/Validate.md`](../../Element/Maintain/Documentation/Rust/Validate.md) -
  the Rust validation harness, its validators and update modes
