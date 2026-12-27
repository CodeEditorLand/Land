# `Script/Validate` — external static validation

Read-only validators for invariants that Rust unit tests cannot see without a
build: generated-artifact drift, Tauri feature/plugin wiring, compile-time
defines and DCE, DTO manifests, runtime TypeScript parsing, and shared
framework standards. No external dependencies; Node 22+.

Run everything:

```powershell
node Script/Validate/RunAll.mjs            # hard errors fail; tracked debt is a warning
node Script/Validate/RunAll.mjs --Strict   # warnings fail too
node Script/Validate/RunAll.mjs --Only profiles,defines --Json
```

Or one validator at a time (`--Help` on any file prints usage):

| Validator | Owns |
| --- | --- |
| `CheckProfiles.mjs` | 48 source pairs → 96 profiles: profile TOMLs, `pairings.toml`, `aliases.toml`, `Profile_Descriptors.rs`, `Presets.rs`, icon keys/art |
| `CheckGolden.mjs` | Byte-exact SHA-256 snapshot of `.config/land/generated/**` (excluding `knowledge-dce/**`) |
| `CheckDefines.mjs` | `Build::Define::Table` ↔ Wind `Defines.ts`; Sky `vite.define`; forbidden `process.env` / dynamic `import.meta.env`; `__LandTiers` `__DEV__` gating |
| `CheckTauriConfig.mjs` | Tauri configs/assets, enabled tauri features vs vendored manifest, required/forbidden features, plugin crate wiring, `[patch.crates-io]` paths |
| `CheckDtoContracts.mjs` | `Common/Configuration/DTO.json` and `Mountain/Configuration/DTO.json` structure, source paths, generated outputs |
| `CheckRuntimeTs.mjs` | Parser/compiler crates in Mountain's normal dependency closure; runtime TS bind/transpile call sites; client `typescript` imports/APIs; runtime `typescript` dependencies |
| `CheckFactDerivedKeys.mjs` | Fact-derived `Generated/Fact/Keys.rs` + `Keys.certificate.json`: hash freshness, `ScmMethods` vs SCM/QuickDiff protocol facts, `LanguageFeatureChannels` vs `Route.rs` arms, consumer re-exports |
| `CheckKnowledgeDceParity.mjs` | Knowledge-DCE `Plan.json`/`Certificate.json`: profile/variant tier values vs `Tier.ts`, capability/shared define coverage, route dispatch vs `ChannelRouteMap.ts`, certificate counts/digests/input hashes |
| `CheckSharedFramework.mjs` | `.fcd` zero, `PartZIndex` disabled, generated placeholders, JSON manifest parsing, Substrate→Element layering, defensive anti-pattern ratchets |
| `CheckBundleDce.mjs` | Post-build JS budget and DCE markers (`__LandTiers`, `__LAND_DEFINES__`, unresolved `import.meta.env`, `process.env`); skips cleanly when no build output exists |

## Ownership boundaries

- Tauri ACL/permissions/capabilities/CSP/command-registry/MIME validation is
  owned by `Script/VerifyTauriSurface.mjs` and `Script/GenerateTauriSurface.mjs`
  (generated-ipc-assets). `CheckTauriConfig.mjs` deliberately does not repeat
  those checks.
- Knowledge-driven DCE plans/certificates are owned by
  `Script/KnowledgeDce.mjs` / `Script/CheckKnowledgeDce.mjs`
  (knowledge-dce-machine) and live under `.config/land/generated/knowledge-dce/`.
  `CheckGolden.mjs` excludes that subtree so freshness has one owner;
  `CheckKnowledgeDceParity.mjs` independently re-derives the expected sets and
  counts (stage-key freshness and the canonical PlanDigest remain with
  `CheckKnowledgeDce --Check`).
- Fact-derived key tables (`Generated/Fact/Keys.rs` + certificate) are owned by
  `Script/DeriveKeys.mjs` (derive-keys-from-facts); `CheckFactDerivedKeys.mjs`
  only re-derives and compares.
- Complementary validators owned elsewhere and not duplicated here:
  `Script/VerifyTauriSurface.mjs`, `Script/GenerateTauriSurface.mjs`,
  `Script/CheckServiceGraph.mjs`, `Script/ValidateNLS.mjs`,
  `Script/VerifyBuildConfig.mjs`, `Script/VerifyTauriGlobalApi.mjs`,
  `Script/VerifyTauriPatchBoundary.mjs`, `Script/VerifyTauriScripts.mjs`,
  `Script/CheckCoverageMatrix.mjs`.
- Rust behavioural/property tests live in the owning crates' `Test/` trees
  (rework-tests-framework); this directory only holds JS validators and their
  pure-function/property tests (`test/*.test.mjs`, run with
  `node --test Script/Validate/test`).

## Update mechanisms

- Intentional generator/profile change:
  `node Script/Validate/CheckGolden.mjs --Update`, then review
  `git diff -- Script/Validate/Golden/GeneratedArtifacts.json`.
- Ratchet debt went down:
  `node Script/Validate/CheckSharedFramework.mjs --UpdateBaseline`, then
  review `git diff -- Script/Validate/Baseline/shared-framework.json`.
  Debt going **up** is an error until the new occurrence is fixed (or, for a
  deliberately accepted change, the baseline is updated with review).
- Never update a golden/baseline to silence a real finding without checking
  the owning generator or source first.

## Exit codes

`0` pass; `1` hard error (or any warning with `--Strict`); `2` bad flags or an
unexpected exception. `--Json` prints `{ name, ok, strict, counts, results }`.

## Notes on warnings

- `CheckTauriConfig` warns about `devtools` / `rustls-tls` / `dynamic-acl` etc.
  still enabled on Mountain's tauri dependency; tauri-dce-integration owns
  their removal. `--Strict` fails until then.
- `CheckRuntimeTs` warns about `oxc_*`/`tsrs_*` reachable through Mountain's
  normal dependencies (`Mountain -> Syntactic -> oxc_*`), the
  `Library/Script.rs` runtime bind wrapper, and debug-host `Script::Bind`
  call sites. Non-debug runtime call sites are errors.
- `CheckBundleDce` markers are warnings unless `--Production` or `--Strict`.
