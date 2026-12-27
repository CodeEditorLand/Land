# Shared Derivation Engine

`Hosted::Derivation` is the single compile-time derivation engine for Land. Elements, build scripts, generators and validators call the same typed Rust API instead of reading generated projections or duplicating derivation logic.

## Contract

- A **domain** is a typed Rust type implementing `Hosted::Derivation::Domain`.
- `Machine::Derive::<D>(&input)` returns `Outcome<D::Output>`: the typed value, content-addressed key, predecessor dependencies, findings and certificate.
- `Machine::Emit::<D>(&input)` derives once and writes the domain's `Artifacts` only when bytes differ, through `Hosted::File::WriteAtomic`.
- `Machine::Check::<D>(&input)` derives once and compares the domain's `Artifacts` with disk without writing; each `Emitted.Changed` row marks a missing or stale artifact.
- A domain's `Fingerprint` covers every direct input: source/fact roots and bytes, AST/fact queries, resolved profile/features/build flags, overlays and invariants, plus any predecessor keys carried in its input.
- Keys are deterministic: `BaseKey = SHA-256(length-prefixed(MachineVersion, D::ID, D::VERSION, fingerprint))`; the final `Key` folds the sorted predecessor keys recorded by nested `Context::Derive` calls.
- `Machine` memoizes typed outputs in memory. `Machine::With_Store(Arc<dyn Store>)` adds an opt-in persistent cache for domains that implement `Encode`/`Decode`; `FileStore` stores one JSON record per base key.
- `Prelude::Prepare(Domain)` is an optional hook run before a fingerprint is computed, so a caller can check or auto-regenerate inputs (for example Rest facts) before the new bytes enter the key. It is idempotent and writes only inputs, never derivation outputs.
- `Context::Derive::<Upstream>(&input)` is the only nested-derivation entry. It records the predecessor, folds its key into the caller and detects cycles. Domains must not call `Machine::Derive` directly from inside `Domain::Derive`.
- `Domain::Provenance(&input, &output, &mut certificate)` is the optional provenance projection called after `Derive` and before the certificate is memoized or persisted. Domains fill `Generator`, `Regen`, `Policy`, `Inputs`, `Outputs`, `Invariants`, `Metadata` (and findings when they are not already reported through `Context::Finding`) so `Outcome.Certificate` and the committed `Land.Certificate/1` document are one value.

## Authoring a domain

```rust
use Hosted::Derivation::{Artifact, Context, Domain, Error, Fingerprint};

pub struct Domain;
pub struct Input { pub Root: std::path::PathBuf }
#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub struct Output { pub Rows: Vec<String> }

impl Domain for Domain {
    type Input = Input;
    type Output = Output;
    const ID: &'static str = "Example.Rows";
    const VERSION: &'static str = "1";

    fn Fingerprint(Input: &Input) -> Result<Fingerprint, Error> {
        let mut Fp = Fingerprint::New();
        Fp.Text(Self::ID);
        Fp.Path(&Input.Root.join("sources/facts.json"))?;
        Ok(Fp)
    }

    fn Derive(Input: &Input, Context: &Context<'_>) -> Result<Output, Error> {
        // pure computation over typed inputs; report diagnostics with Context.Finding
        Ok(Output { Rows: Vec::new() })
    }

    fn Encode(Output: &Output) -> Option<Vec<u8>> { serde_json::to_vec(Output).ok() }
    fn Decode(Bytes: &[u8]) -> Option<Output> { serde_json::from_slice(Bytes).ok() }
    fn Artifacts(_Input: &Input, Output: &Output) -> Vec<Artifact> {
        vec![Artifact::New("generated/rows.json", format!("{:?}", Output.Rows))]
    }

    fn Provenance(_Input: &Input, _Output: &Output, Certificate: &mut Hosted::Derivation::Certificate) {
        Certificate.Generator = "Example Rows".into();
        Certificate.Regen = "cargo run -q -p Maintain -- Derivations Emit --Only Example.Rows".into();
        Certificate.Policy = "CheckedIn".into();
        Certificate.Outputs = vec![Hosted::Certificate::DigestRow::From_Text("generated/rows.json", "").With_Policy("CheckedIn")];
    }
}
```

Callers:

```rust
let outcome = Hosted::Derivation::Machine::New().Derive::<Domain>(&input)?;
let rows = outcome.Value.Rows; // typed, no file or JSON parse
```

For nested stages call `Context.Derive::<Upstream>(&input)` and use the returned typed value; the upstream key becomes a predecessor of the caller's key.

## Registered domains

`Maintain::Derivation::Catalog` is the one registry of wired domains:

| Domain type | ID | Typed output |
| --- | --- | --- |
| `Derivation::FactKeys::Domain` | `Maintain.FactKeys` | `Keys`, `Certificate`, `Scm`, `Language` |
| `Derivation::KnowledgeDce::Domain` | `Maintain.KnowledgeDce` | `Ok`, `Plan`, `Certificate`, `State`, `Texts`, `Invariants`, `Stages`, `Services` |
| `Derivation::ServiceGraph::Domain` | `Maintain.ServiceGraph` | `ServiceGraph::Result::Struct` |
| `FeatureMatrix::Derive::Domain` | `Maintain::FeatureMatrix` | `FeatureMatrix::Matrix::Matrix` |
| `Store::Build::Freeze::Platform::Derivation::PlatformFreeze` | `Store.Freeze.Platform` | platform freeze output |
| `Tools::Derive::TauriSurfaceDomain` | `tools.tauri-surface` | certificate + rendered files |
| `Tools::Derive::BuildConfigDomain` | `tools.build-config` | validator rows |
| `Tools::Derive::NlsDomain` | `tools.nls` | validator rows |
| `Provenance::Domain::Domain` | `Maintain.Provenance` | generated-artifact provenance manifest |
| `Derivation::RestFacts::Domain` | `Maintain.RestFacts` | Rest fact snapshot with freshness prelude |
| `ContributionGraph::Derive::Domain` | `Maintain.ContributionGraph` | VS Code contribution graph with profile liveness |

`Catalog::All()` lists the entries, `Catalog::Validate()` reports structural registry findings (including non-canonical id spelling), `Catalog::Json()` projects `Land.DerivationCatalog/1`, `Catalog::Run_All(&Machine, &Root)` derives every domain, and `Catalog::Shared_Machine()` returns a process-wide machine carrying the `Facts::Prelude` so memoization survives across calls. Every row also carries `Emit` and `Check` function pointers: `Catalog::{Find, Emit_One, Check_One, Emit_All, Check_All}` select rows by id and drive `Machine::Emit` / `Machine::Check`, so one catalog-driven CLI verb covers the whole registry:

```powershell
cargo run -q -p Maintain -- Derivations List
cargo run -q -p Maintain -- Derivations Emit --Only Maintain.FeatureMatrix,Store.Freeze.Platform
cargo run -q -p Maintain -- Derivations Check
```

`Emit` ensures facts with `Facts::Ensure::Auto` and writes every changed artifact write-if-changed; `Check` verifies facts read-only with `Facts::Ensure::Check`, names every stale or missing artifact and exits 1 without writing. Domains without emitted artifacts (`Maintain.ServiceGraph`, `tools.build-config`, `tools.nls`, `Maintain.RestFacts`) emit/check an empty list; `Store.Freeze.Platform` is a build-only certificate (policy `BuildOnly`) emitted on request but not expected in the repository, so its catalog `Check` is a no-op. Convenience helpers (`Tools::Derive::DeriveTauriSurface`/`EmitTauriSurface`/`DeriveBuildConfig`/`DeriveNls`, `ContributionGraph::Derive::{Derive,Emit}`) run on the same shared machine.

## Cache and provenance ownership

- `Hosted::Derivation::Machine` memo is the in-build reuse layer; `FileStore` is the opt-in typed-result persistent cache keyed by base key and validated against machine/domain version, final key and decode success.
- `KnowledgeDce` keeps its domain-specific `State.json` stage cache for its internal ingest/knowledge/decide/services/plan chain; the shared engine wraps the whole machine as one typed domain.
- `Eliminate::Stage::Emit::Cache` caches emitted file bytes by output path and input digest; it is not a typed derivation-result cache.
- `Store::Build::Generation` owns artifact lifecycle states, effects and receipts. `Hosted::Derivation` owns pure compute, content-addressed keys, certificates and write-if-changed projection; a generator computes through the engine and records lifecycle in the generation ledger.
- `Hosted::Provenance` owns generated-file banner wording only. `Hosted::Derivation::Certificate` is the canonical `Land.Certificate/1` provenance (schema, machine, domain, generator, version, base input key, final key, dependencies, stages, inputs, outputs, findings, invariants, regen, policy, metadata) and every registered domain stamps it through `Domain::Provenance`. Artifact domains (`FactKeys`, `KnowledgeDce`, `TauriSurface`, `FeatureMatrix`, `ContributionGraph`, `Provenance`, `PlatformFreeze`) emit a `Land.Certificate/1` certificate file; validator-only domains (`ServiceGraph`, `BuildConfig`, `Nls`, `RestFacts`) stamp `DirectiveOnly` certificates in memory. The former `Land.PlatformFreeze/1`, `feature-matrix/1` certificate and `Land.TauriSurface.certificate/1` shapes are retired.

## Adding a domain

1. Implement `Hosted::Derivation::Domain` in the domain's own module (keep parsing and policy there).
2. Make `Fingerprint` content-based and cover every direct input; bump `VERSION` on semantic changes.
3. Keep `Derive` pure and write nothing; report diagnostics through `Context::Finding`; project output to `Artifacts` for `Machine::Emit`.
4. Implement `Provenance` with a non-empty `Generator`, exact `Regen` command, closed `Policy` (`CheckedIn`/`BuildOnly`/`Mixed`/`DirectiveOnly`), digest rows and invariants, and render the certificate through `Hosted::Certificate::JSON`.
5. Add the adapter type to `Derivation::Catalog::All()` with `Run`, `Emit` and `Check` closures, and pin its ID in `Test/Derivation/Machine.rs`.
6. Add parity/caching/provenance tests; never write repository artifacts from tests.
