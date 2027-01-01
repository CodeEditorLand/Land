# Shared Derivation Engine

`Hosted::Derivation` is the single compile-time derivation engine for Land.
Elements, build scripts, generators and validators call the same typed Rust API
instead of reading generated projections or duplicating derivation logic.

## Contract

- A **domain** is a typed Rust type implementing `Hosted::Derivation::Domain`.
- `Machine::Derive::<D>(&input)` returns `Outcome<D::Output>`: the typed value,
  content-addressed key, predecessor dependencies, findings and certificate.
- `Machine::Emit::<D>(&input)` derives once and writes the domain's `Artifacts`
  only when bytes differ, through `Hosted::File::WriteAtomic`.
- `Machine::Check::<D>(&input)` derives once and compares the domain's
  `Artifacts` with disk without writing; each `Emitted.Changed` row marks a
  missing or stale artifact.
- A domain's `Fingerprint` covers every direct input: source/fact roots and
  bytes, AST/fact queries, resolved profile/features/build flags, overlays and
  invariants, plus any predecessor keys carried in its input.
- Keys are deterministic:
  `BaseKey = SHA-256(length-prefixed(MachineVersion, D::ID, D::VERSION, fingerprint))`;
  the final `Key` folds the sorted predecessor keys recorded by nested
  `Context::Derive` calls.
- `Machine` memoizes typed outputs in memory.
  `Machine::With_Store(Arc<dyn Store>)` adds an opt-in persistent cache for
  domains that implement `Encode`/`Decode`; `FileStore` stores one JSON record
  per base key. Both `Derivation::KnowledgeDCE::Domain` and
  `Derivation::ServiceGraph::Domain` implement the codec: `KnowledgeDCE`
  round-trips its typed output and `ServiceGraph` round-trips the complete typed
  `Result::ServiceGraphResultRow` (graph, analysis, bag, Tauri state, summary
  and findings).
- `Prelude::Prepare(Domain)` is an optional hook run before a fingerprint is
  computed, so a caller can check or auto-regenerate inputs (for example Rest
  facts) before the new bytes enter the key. It is idempotent and writes only
  inputs, never derivation outputs.
- `Context::Derive::<Upstream>(&input)` is the only nested-derivation entry. It
  records the predecessor, folds its key into the caller and detects cycles.
  Domains must not call `Machine::Derive` directly from inside `Domain::Derive`.
- `Domain::Provenance(&input, &output, &mut certificate)` is the optional
  provenance projection called after `Derive` and before the certificate is
  memoized or persisted. Domains fill `Generator`, `Regen`, `Policy`, `Inputs`,
  `Outputs`, `Invariants`, `Metadata` (and findings when they are not already
  reported through `Context::Finding`) so `Outcome.Certificate` and the
  committed `Land.Certificate/1` document are one value.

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

For nested stages call `Context.Derive::<Upstream>(&input)` and use the returned
typed value; the upstream key becomes a predecessor of the caller's key.

## Registered domains

`Maintain::Derivation::Catalog` is the one registry of wired domains:

| Domain type                                                  | ID                           | Typed output                                                                      |
| ------------------------------------------------------------ | ---------------------------- | --------------------------------------------------------------------------------- |
| `Derivation::FactKeys::Domain`                               | `Maintain.FactKeys`          | `Keys`, `Certificate`, `SCM`, `Language`                                          |
| `Derivation::KnowledgeDCE::Domain`                           | `Maintain.KnowledgeDCE`      | `Ok`, `Plan`, `Certificate`, `State`, `Texts`, `Invariants`, `Stages`, `Services` |
| `Derivation::ServiceGraph::Domain`                           | `Maintain.ServiceGraph`      | `ServiceGraph::Result::ServiceGraphResultRow`                                     |
| `FeatureMatrix::Derive::Domain`                              | `Maintain::FeatureMatrix`    | `FeatureMatrix::Matrix::Matrix`                                                   |
| `Store::Build::Freeze::Platform::Derivation::PlatformFreeze` | `Store.Freeze.Platform`      | platform freeze output                                                            |
| `Tools::Derive::TauriSurfaceDomain`                          | `tools.tauri-surface`        | certificate + rendered files                                                      |
| `Tools::Derive::BuildConfigDomain`                           | `tools.build-config`         | validator rows                                                                    |
| `Tools::Derive::NLSDomain`                                   | `tools.nls`                  | validator rows                                                                    |
| `Provenance::Domain::Domain`                                 | `Maintain.Provenance`        | generated-artifact provenance manifest                                            |
| `Derivation::RestFacts::Domain`                              | `Maintain.RestFacts`         | Rest fact snapshot with freshness prelude                                         |
| `ContributionGraph::Derive::Domain`                          | `Maintain.ContributionGraph` | VS Code contribution graph with profile liveness                                  |
| `Derivation::Conformance::Domain`                            | `Maintain.Conformance`       | canonical provenance certificate for the recorded Reactor conformance rows        |

`Catalog::All()` lists the entries, `Catalog::Validate()` reports structural
registry findings (including non-canonical id spelling) through the typed
`Registry` tables and `::GeneratorRegistry` ledger rows,
`Catalog::Ledger_Findings(&Root)` compares the published
`DerivedGenerationRegistry` rows with those tables through
`Registry::Ledger_Findings`, and `Registry::Projection::Rows()` publishes that
derived ledger projection. There is no catalog JSON document: the typed
`Registry::Ledger::Fn()` view and the provenance manifest (`Provenance`) are the
canonical metadata owners. `Catalog::Run_All(&Machine, &Root)` derives every
domain, and `Catalog::Shared_Machine()` returns a process-wide machine carrying
the `Facts::Prelude` so memoization survives across calls. Every row also
carries `Emit` and `Check` function pointers:
`Catalog::{Find, Emit_One, Check_One, Emit_All, Check_All}` select rows by id
and drive `Machine::Emit` / `Machine::Check`, so one catalog-driven CLI verb
covers the whole registry:

```powershell
cargo run -q -p Maintain -- Derivations List
cargo run -q -p Maintain -- Derivations Emit --Only Maintain.FeatureMatrix,Store.Freeze.Platform
cargo run -q -p Maintain -- Derivations Check
```

`Emit` ensures facts with `Facts::Ensure::Auto` and writes every changed
artifact write-if-changed; `Check` verifies facts read-only with
`Facts::Ensure::Check`, names every stale or missing artifact and exits 1
without writing. `Catalog::Check_One` and `Catalog::Check_All` also enter
`Facts::Read_Only` for the duration of the row check, so even a direct library
caller of the shared machine's facts prelude verifies and refuses stale facts
instead of regenerating them. Domains without emitted artifacts
(`Maintain.ServiceGraph`, `tools.build-config`, `tools.nls`,
`Maintain.RestFacts`) emit/check an empty list; `Store.Freeze.Platform` is a
build-only certificate (policy `BuildOnly`) emitted on request but not expected
in the repository, so its catalog `Check` is a no-op. Convenience helpers
(`Tools::Derive::DeriveTauriSurface`/`EmitTauriSurface`/`DeriveBuildConfig`/`DeriveNLS`,
`ContributionGraph::Derive::{Derive,Emit}`) run on the same shared machine.

The bespoke `Maintain FeatureMatrix` and `Maintain FactKeys` handlers are thin
mappings onto `Catalog::{Emit_One,Check_One}` for their catalog rows, and
`Maintain ContributionGraph Emit` routes through `Catalog::Emit_One`;
`ContributionGraph Check` stays on `Gate::Check` because it also verifies the
graph digest, schema, row counts, compiled-table digest and error findings.
`Maintain KnowledgeDCE` keeps its owner-level handler because it exposes
`--Profile`/`--Variant`/`--NoServices`/`--Out` and the typed stage report; its
non-writing derive path still uses the same `Run::Fn_Ingested` shell as the
catalog row.

## Store derived knowledge

Derived rows live in `Target/Knowledge.redb` under the typed `Store::Derived`
kinds: `Store::Derived::Kind::All()` has 26 kinds, and `Store::Derived::Codec`
maps each kind to its stable codec tag (tag 19 is `Container`). The derived
table formerly named `SurfaceDescriptor` is `Kind::DerivedKindEnum::Container` /
`Table::Derived::Container` / `DerivedContainer` (`Land.Derived.Container/1`,
codec tag 19 unchanged); `Kind::DerivedKindEnum::Surface` /
`Table::Derived::Surface` / `DerivedSurface` (codec tag 18) remains the separate
generated-surface and override row table.

Store/Knowledge Carrier group families are `Container`, `ContainerChannel`,
`ContainerRoute`, `ContainerDelivery`, `ContainerFacet`, `ContainerPlaceholder`
and `ContainerMeasurement`:

- tables `KnowledgeContainer`, `KnowledgeContainerChannel`,
  `KnowledgeContainerRoute`, `KnowledgeContainerDelivery`,
  `KnowledgeContainerFacet`, `KnowledgeContainerPlaceholder` and
  `KnowledgeContainerMeasurement`;
- projections `containers`, `container_channels`, `container_routes`,
  `container_deliveries`, `container_facets`, `container_placeholders` and
  `container_measurements`.

See [Container / Carrier Algebra][ContainerCarrierAlgebraDoc] for the row
algebra and Store/Knowledge ownership rules.

## Cache and provenance ownership

- `Hosted::Derivation::Machine` memo is the in-build reuse layer; `FileStore` is
  the opt-in typed-result persistent cache keyed by base key and validated
  against machine/domain version, final key and decode success.
- `KnowledgeDCE` keeps its domain-specific `State.json` stage cache for its
  internal ingest/knowledge/decide/services/plan chain; the shared engine wraps
  the whole machine as one typed domain.
- `Derivation::KnowledgeDCE::Input::New(Root)` owns one lazily initialized
  `Ingest::Ingested` snapshot per input value. `Fingerprint` and `Derive` of one
  `Machine::Derive` call share that snapshot, so a cache miss ingests the DCE
  sources once instead of twice; `Ingest_Count()` reports `0` before first use
  and `1` afterwards. `KnowledgeDCE::Run::Fn_Ingested(Root, Options, &Ingested)`
  runs the shell over a caller-owned snapshot and `Run::Fn` delegates to it
  after its one ingest. Reusing one `Input` value reuses its snapshot and key;
  construct a fresh `Input` for each lookup that must observe changed sources.
- `Eliminate::Stage::Emit::Cache` caches emitted file bytes by output path and
  input digest; it is not a typed derivation-result cache.
- `Store::Build::Generation` owns artifact lifecycle states, effects and
  receipts. `Hosted::Derivation` owns pure compute, content-addressed keys,
  certificates and write-if-changed projection; a generator computes through the
  engine and records lifecycle in the generation ledger.
- `Hosted::Provenance` owns generated-file banner wording only.
  `Hosted::Derivation::Certificate` is the canonical `Land.Certificate/1`
  provenance (schema, machine, domain, generator, version, base input key, final
  key, dependencies, stages, inputs, outputs, findings, invariants, regen,
  policy, metadata) and every registered domain stamps it through
  `Domain::Provenance`. Artifact domains (`FactKeys`, `KnowledgeDCE`,
  `TauriSurface`, `FeatureMatrix`, `ContributionGraph`, `Provenance`,
  `PlatformFreeze`, `Conformance`) emit a `Land.Certificate/1` certificate file;
  validator-only domains (`ServiceGraph`, `BuildConfig`, `NLS`, `RestFacts`)
  stamp `DirectiveOnly` certificates in memory. The former
  `Land.PlatformFreeze/1`, `feature-matrix/1` certificate and
  `Land.TauriSurface.certificate/1` shapes are retired.
- `Maintain.Conformance` attests the typed
  `Store::Derived::Kind::ReactorConformanceCertificate` rows in
  `Target/Knowledge.redb` published by the gated Mountain export test and emits
  `Certificates.certificate.json` beside the conformance sources. `Fingerprint`
  covers the canonical derived-row digest plus every `.rs` file under
  `ReactorConformance/` and `Substrate/Reactor/Source/Conformance*`; `Derive`
  validates schema version, generator, sorted unique `(endpoint, family)` rows,
  counts, report totals/fidelity, exact-endpoint derivation and the conformance
  exactness rules (`exact` only for a behavioural certificate with at least one
  check and zero failed/unsupported/gaps; structural certificates never
  `Exact`). The certificate records `Metadata.Evidence = "RecordedManifestOnly"`
  and `Metadata.BehaviouralSuitesExecuted = false`: it attests the recorded rows
  and verdicts, it never executes a suite and never upgrades a recorded result.
  Refreshing the rows still requires the gated Mountain export test
  (`LAND_CONFORMANCE_WRITE=1 cargo test -p Mountain --offline --lib --features ReactorBackend ReactorConformance -- IPC::ReactorConformance`),
  followed by
  `cargo run -q -p Maintain -- Derivations Emit --Only Maintain.Conformance` and
  `Maintain Provenance`; `ConformanceGate` reports a stale certificate or
  inconsistent rows.

## Adding a domain

1. Implement `Hosted::Derivation::Domain` in the domain's own module (keep
   parsing and policy there).
2. Make `Fingerprint` content-based and cover every direct input; bump `VERSION`
   on semantic changes.
3. Keep `Derive` pure and write nothing; report diagnostics through
   `Context::Finding`; project output to `Artifacts` for `Machine::Emit`.
4. Implement `Provenance` with a non-empty `Generator`, exact `Regen` command,
   closed `Policy` (`CheckedIn`/`BuildOnly`/`Mixed`/`DirectiveOnly`), digest
   rows and invariants, and render the certificate through
   `Hosted::Certificate::JSON`.
5. Add the adapter type to `Derivation::Catalog::All()` with `Run`, `Emit` and
   `Check` closures, and pin its ID in `Test/Derivation/Machine.rs`.
6. Add parity/caching/provenance tests; never write repository artifacts from
   tests.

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
[ContainerCarrierAlgebraDoc]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/ContainerCarrierAlgebra.md
