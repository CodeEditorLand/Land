# Shared primitives ownership map

This page is the canonical owner index for domain-neutral primitives that were
previously duplicated inside Elements. It complements the per-crate contracts in
each `Source/Library.rs`: the contract states what the owner guarantees, and
this page states which owner an Element must call instead of re-implementing a
mechanism locally.

Related: [Architecture][ArchitectureDoc], [Rust
Infrastructure][RustInfrastructureDoc], and the per-crate contract in
`Substrate/Hosted/Source/Library.rs`.

## Rules

- **One owner per mechanism.** Extend the owner listed below; do not add a
  second local table, hash loop, backoff formula, wildcard matcher or escaper
  inside an Element.
- **Substrates never import Elements.** Every owner below lives in
  `Substrate/Hosted/` and depends only on `Spatial` plus external crates.
- **Prefer static tables and pure functions.** `Hosted::MIME::FromExtension` is
  a `const` row table scanned without allocation; `Hosted::Glob::Match` and
  `Hosted::Backoff` are pure; nothing builds a runtime map or spawns work.
- **Callers keep policy.** Fallback values (`application/octet-stream` vs
  `None`), error prefixes, jitter, retry budgets, sleeps and telemetry stay with
  the Element. Only the shared decision moves.
- **Defensive by construction.** Shared functions are total: no panic on unknown
  extensions, malformed hex, huge attempt counts or empty patterns.

## Canonical schema owner: Container / Carrier Algebra and Type Ontology

The canonical row/relation schema is the Container / Carrier Algebra, owned by
the domain-neutral `Substrate/Carrier` crate (package and library `Carrier`,
root `Source/Library.rs`) and re-exported by `Common::Notice`
(`pub use Carrier::*;` plus Common domain subjects). The Canonical Type Ontology
metadata layer lives at `Substrate/Carrier/Source/Ontology.rs` +
`Source/Ontology/**` (re-exported at the Carrier root and through
`Common::Notice`), with its typed migration manifest at
`Substrate/Carrier/Source/Ontology/Migration.rs` + `Migration/**`. See
[Container / Carrier Algebra][ContainerCarrierAlgebraDoc].

- **One row constructor.** `Container<Subject: Kind, ...18 slot generics>` is
  the universal row; `Notice<Subject: Kind>` is its alias/Item role;
  `Row<Subject> = Item<Subject> = Container<Subject>`; `Kind` binds the typed
  slots and body validator.
- **One relation join.** `Link<R> = Container<RelationSubject<R>>`;
  `Edge<R> = Link<R>`; closed `RelationKind::Enum` and `Relation` trait markers;
  links resolve to existing `NoticeID`/`EntityID`.
- **One facet model.** `Facet = Container<FacetKind>` with typed `Facets` keyed
  by the closed `NoticeFacet` enum; no stringly property bags.
- **One transport model.** `Channel`, `NoticeChannelRoute`,
  `NoticeChannelDelivery`; re-exported through `Common::Notice`;
  `Surface::Channel` is a domain view over the core types.
- **One hole model.** `Placeholder` typed holes for expected unresolved
  Entities; never a Link and never a null target.
- **One measurement unit.** `1 Container = 1 C` with typed `ContainerCount`/
  `ContainerWeight`/`ContainerRatio`/`ContainerMeasure`/`ContainerDimension`;
  gates reject ad-hoc counters and non-Container metrics.
- **One ontology layer.** `TypeDescriptor` is a Container row
  (`TypeID = NoticeID/EntityID`); `TypeRegistry` is a Container/Registry view;
  `TypeGraph` is the Notice/Link graph; `TypeRelation` is `Link<R>` markers;
  `TypeFamily`/`TypeCategory`/`MetaType`/`TypeRole`/`Capability` are closed
  enums or descriptor rows/facets, never an inheritance tree or a parallel
  registry; `UniversalType` is a Container metadata view, not a root. The
  migration manifest is typed rows with `MigrationStatus::Enum` and
  `CompatibilityRequirement::Enum` (no JSON, no stringly properties).
- **One owner per concept.** Superseded `Surface::Graph`/`Schema`/`Closure`/
  `SurfaceTaxonomy` copies, `Schema` trait/`Instance`/`Catalog`/`Knowledge`/
  `Buffer` duplicates, `FacetDescriptor`, `Schema_Instance*`/
  `Role_Specialization*`/`Schema_Node*` macros and duplicate
  `TypeShape`/`State`/`Measurement`/`Pattern`/`Validate`/`NoticeCompat`/
  `NoticeEdge`/`NoticeNode`/`NoticeGap` primitives are deleted in the same
  change that migrates their consumers. Domain namespaces over the one schema
  stay (`Surface::TypeShape`, `Surface::Kind`, `Surface::Pattern`,
  `Surface::State`, `Surface::Validate`, `Surface::Measurement`,
  `Surface::Descriptor`, `Surface::Gap`, `Surface::Report`, `Surface::Project`,
  `Surface::Operation`, `Surface::Process`, `Surface::Knowledge`,
  `Surface::Effect`, `Surface::Facet`, `Surface::Channel`, `Surface::Mapping`);
  aliases derive from the one schema; no parallel tables/registries/caches.
  `NoticeBody`/`NoticeRow` were deleted (task-64); use `Row<SurfaceKind>`/
  `Container<SurfaceKind>` (the typed row body is `SurfaceDescriptorRow`).
- **Dependency direction.** `Substrate/Store`, `Tabular` and `Fact` depend on
  the `Substrate/Carrier` core and never on `Element/Common`; `Common::Notice`
  re-exports the core and adds Common domain subjects.
  `Common::Services::Surface` is the interface-facing service-contract module;
  the transport policy enum `Common::Communication::Transport::Policy::Carrier`
  is renamed `TransportCarrier`.
- **Framework models.** `Substrate/Carrier/Source/MeasureRowModel.rs` and
  `SchemaModel.rs` own the measurement law algebra and measurement rows;
  `LawModel.rs` owns the closed `LawFamily`/`LawKind` registry (`C1`-`C6`,
  `L1`-`L14`, `N1`-`N8`, `A1`-`A8`; 36 laws) with
  `LawRow`/`LawViolation`/`Law_Coverage`; `TermModel.rs` owns `Term` syntax and
  `Interpret`/`Reify_Entity`/`Morphism`; `ConnectorModel.rs` owns
  `Connector`/`Projection` descriptors (boundary stays
  `Hosted::Boundary::Descriptor`). The Maintain telemetry crate and CLI verb are
  `TelemetryStack`; the root compose directory is `TelemetryStack/`; the
  Option-like kernel row is `Kernel::Optional`; telemetry stack rows and
  documents use the `TelemetryStack` name.
- **Alembic register owners.** `Substrate/Carrier/Source/AlembicModel.rs` owns
  `AlembicFlow`/`AlembicRegister`/`AlembicBenchmark`/`AlembicBenchmarkReport`/
  `AlembicTransformation`, `Seed_Register()` and laws A1-A8;
  `Substrate/Store/Source/Derived/Alembic.rs` owns the derived persistence
  (`AlembicFlow` codec tag 22 / `DerivedAlembicFlow`; `AlembicBenchmarkReport`
  codec tag 23 / `DerivedAlembicBenchmarkReport`;
  `Rows`/`Publish`/`Read`/`Read_Report` and row codecs);
  `Element/Maintain/CodegenFramework/Source/AlembicRegister.rs` + the
  `Maintain.Codegen.Alembic` GeneratorRegistry row (verb `Alembic`, operation
  order 27) own `Documentation/GitHub/AlembicRegister.md` and the TypeScript
  mirrors `Element/Common/TypeScript/{Interface,Function}/Alembic.ts`; Maintain
  Validate validator `alembic-register` and named Gate `AlembicRegisterCheck`
  own the law, single-owner and freshness enforcement.

## Canonical owners

| Capability                                                                          | Canonical owner                                                                                               | Migrated former owners                                                                                                                                                                                                                                                                                                                                        | Notes                                                                                                                                                                                                                                                                                                                                            |
| ----------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| SHA-256 over bytes and files                                                        | `Hosted::Digest::Bytes::Fn`, `Hosted::Digest::File::Fn`                                                       | Rest `Build::Cache::Hash` (hand-rolled SHA-256), Mountain `Build::Reactor::Digest` (hand-rolled SHA-256)                                                                                                                                                                                                                                                      | `sha2` lives only in Hosted. Rest keeps only `Hash::Digest` as a cache-key call site; Mountain keeps only the reactor format tag and transpiler input.                                                                                                                                                                                           |
| SHA-256 shape validators                                                            | `Hosted::Digest::Is_Canonical::Fn` (64 lowercase hex), `Hosted::Digest::Is_Valid::Fn` (64 hex, either case)   | Removed local `Is_Digest` definitions and call sites in Rest `Build::Cache`, Maintain `Bundle::Cache::Marker` + `Outputs`, Maintain `SettleRegistries::Reactor` + its tests, Mountain `Build::Reactor::Manifest`; Mountain Gallery `Is_SHA256_Hex` and Mountain `ExtensionInstall::Expected_Checksum` now delegate                                            | Validators are shape checks only; they never hash. User-supplied digests use `Is_Valid`, stored canonical digests use `Is_Canonical`. No wrapper named `Is_Digest` remains in Element crates.                                                                                                                                                    |
| Lowercase hex encoding                                                              | `Hosted::Hex::Fn`                                                                                             | Grove `Workspace::Support::Encoding::HexEncode`                                                                                                                                                                                                                                                                                                               | Existing Maintain callers already delegated here; Water is a retired research archive.                                                                                                                                                                                                                                                           |
| Hexadecimal decoding                                                                | `Hosted::Hex::Decode::Fn`                                                                                     | Grove `Workspace::Support::Encoding::HexDecode`                                                                                                                                                                                                                                                                                                               | Whitespace is ignored; odd digit counts and non-hex characters are refused with descriptive errors. Grove maps the error to its `workspace.encode:` prefix.                                                                                                                                                                                      |
| HTTP media types (`Content-Type`)                                                   | `Hosted::MIME::FromExtension::Fn`, `FromPath::Fn`, `FromURL::Fn`, `Bare::Fn`                                  | Cache `AssetMemoryMap::MIMEFromExtension`, Rest `HTTP::MIME`, Mountain `Scheme::MIMEFromExtension`, Mountain `LocalhostPlugin::MIMEFromURL`                                                                                                                                                                                                                   | One `const ROWS` table in `Hosted::MIME::FromExtension`. Elements keep only their fallback (`application/octet-stream` or `None`) and, for Mountain's scheme handler, the bare-type view. Source-language classification for indexing (Air `Indexing::...::DetectMIMEType`, `text/x-rust` and similar) is a different policy and stays with Air. |
| Exponential backoff arithmetic                                                      | `Hosted::Backoff::Exponential::Fn` (Duration), `Hosted::Backoff::Millis::Fn` (u64 ms)                         | Common `Transport::Message::Config::EffectiveRetryDelay` (base doubling), Air `Utility::CalculateBackoffDelay`, Air `RetryManager::CalculateAdaptiveRetryDelay` (`ServerError` arm), Air `DownloadFileWithRetry`, Air `ConfigHotReload::Reload`, Air `UpdateManager::FetchUpdateInfo`, Vine `ConnectToSideCar`, Mountain `MonitorCocoonHealthTask::CheckOnce` | Bounded doubling with saturating overflow and a 30-bit shift cap. Jitter, retry budgets, sleeps, error classification and telemetry stay with each caller.                                                                                                                                                                                       |
| `*` / `?` wildcard matching                                                         | `Hosted::Glob::Match::Fn`                                                                                     | Grove `LanguageSurface::Languages::GlobMatch`, Mountain `Proxy_Bypass::Glob_Matches`                                                                                                                                                                                                                                                                          | Whole-text Unicode match; `*` is any run and `?` is one character. `globset` callers that need character classes or path semantics (Maintain `CLIEliminate::Process::Glob`) stay on `globset`.                                                                                                                                                   |
| HTML escaping                                                                       | `Hosted::Escape::HTML::Fn`                                                                                    | Maintain `Manual::Render::Escape_Attr`                                                                                                                                                                                                                                                                                                                        | Escapes `&`, `<`, `>`, `"`; leaves `'` alone.                                                                                                                                                                                                                                                                                                    |
| XML escaping                                                                        | `Hosted::Escape::XML::Fn`                                                                                     | Mountain `HostMisc::Platform::XML_Escape`, Mountain `BundleInfoPlist::XML_Escape`                                                                                                                                                                                                                                                                             | Escapes the five predefined XML entities including `'`.                                                                                                                                                                                                                                                                                          |
| Boolean switch tokens / environment truthiness                                      | `Hosted::Text::Flag::Parse`, `Hosted::Text::Truthy::Fn`                                                       | (already canonical; used by Common, Air, Grove, Mountain, Mist, Rest, Vine)                                                                                                                                                                                                                                                                                   | Do not add local `"true" \| "1"` parsing; use `Flag` when a typo must be refused and `Truthy` for permissive environment/config switches.                                                                                                                                                                                                        |
| Path normalisation                                                                  | `Hosted::Path` (re-export of `Spatial::Path`)                                                                 | (already canonical)                                                                                                                                                                                                                                                                                                                                           | Do not add local separator, slug, relative or strip-suffix helpers.                                                                                                                                                                                                                                                                              |
| Bounded retry policy (attempt clamp, fixed/exponential backoff, best-effort marker) | `Hosted::Execution::BestEffort::RetryPolicy` (`MAX_ATTEMPTS` = 16; Reactor implements `AttemptPolicy` for it) | Reactor `Operation::RetryPolicy` (deleted duplicate clamp/backoff and `best_effort`)                                                                                                                                                                                                                                                                          | One clamp/backoff owner; exponential arithmetic delegates to `Hosted::Backoff::Exponential::Fn`. Reactor's `AttemptPolicy` implementation retries every error and maps `is_best_effort` to `Degraded`; Hosted `Attempt::run` still reports `Failed` on exhaustion.                                                                               |

## Compile-time and zero-cost notes

- `Hosted::MIME::FromExtension::ROWS` is a `const &[(&str, &str)]`; lookups
  compare ASCII case-insensitively and allocate nothing. The match is a static
  table, not a runtime `HashMap` build.
- `Hosted::MIME::FromExtension::Fn`, `FromPath::Fn`, `FromURL::Fn`, `Bare::Fn`,
  `Hosted::Backoff::*`, `Hosted::Glob::Match::Fn`, `Hosted::Hex::Fn` and
  `Hosted::Escape::*` are pure and can be inlined into callers;
  `Hosted::Digest::Is_Valid`/`Is_Canonical` are constant-shape checks over the
  input text.
- Remaining candidates for compile-time specialisation are listed under Deferred
  below; none require a new runtime registry.

## Deferred candidates

These were audited but deliberately not migrated in this pass. Each needs a
larger behavioural gate or has only one real consumer today.

| Candidate                                                                                                                                                                                                                                  | Current location(s)                                                                                                                                                                                                                                                                                                    | Why deferred                                                                                                                                                                                                                                                                 | Recommended future owner                                                                                                                         |
| ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------ |
| Token-bucket rate limiting                                                                                                                                                                                                                 | Air `Security::RateLimit::{RateLimiter,TokenBucket}` (per-IP/per-client request buckets) and Air `Downloader::RateLimit::TokenBucket` (byte bandwidth bucket)                                                                                                                                                          | Two different bucket policies (request count vs bytes, blocking `consume` vs try-consume) and only one Element consumes both; unifying them changes throttling behaviour.                                                                                                    | `Hosted` or `Reactor` pure token-bucket core after a behavioural gate; Air keeps policy.                                                         |
| Full retry policy / error classification / budget / broadcast                                                                                                                                                                              | Air `Resilience::Retry::{RetryPolicy,RetryBudget,RetryManager,RetryEvent}`                                                                                                                                                                                                                                             | Carries Air-specific telemetry (`broadcast` events, `dev_log`, error classification map) and known documented limits (NaN jitter, unordered classification). Only the doubling arithmetic was moved.                                                                         | Use the shared `Hosted::Execution::BestEffort::RetryPolicy` for the pure retry value; keep telemetry and budgets with Air.                       |
| Remaining Air `Utility` helpers (`FormatBytes`, `ParseDurationToMillis`, `SanitizeForLogging`, `ValidateFilePath`, `ValidateURL`, `ValidatePort`, `ValidateStringLength`, `CurrentTimestamp*`, `TimestampToISO8601`, `GenerateRequestID*`) | `Element/Air/Configuration/Source/Library.rs` inline `Utility` module                                                                                                                                                                                                                                                  | No second consumer found in the current tree for these exact shapes; `SanitizeForLogging` panics on a non-UTF-8-boundary `MaxLength` and `ParseDurationToMillis` returns `AirError::Internal`. Extracting now would be speculative and needs a defensive API decision first. | `Hosted::Text`/`Hosted::Time` once a second Element needs the same shape; fix the boundary/panic and error mapping at extraction time.           |
| Single-line / path-field validators                                                                                                                                                                                                        | Rest `Build::Cache::Valid_Path`, Maintain `Bundle::Cache::Marker::Valid_Path`, Maintain `SettleRegistries::Reactor::Valid_Name`                                                                                                                                                                                        | Small and similar but each encodes a different record grammar (TSV field vs bundle marker vs registry name); only two or three sites each.                                                                                                                                   | Revisit if a third identical grammar appears; otherwise keep with the record owner.                                                              |
| Generic registries / handler maps                                                                                                                                                                                                          | Maintain `Template::Registry`, `Policy::Registry`, `CodegenSync::Sync::Registry`, `Console::Dispatch::Reduce::Registry`, the `Derive*` leaf-crate handler registries; Vine `Multiplexer::Registry`; Mist `WebSocket::Registry`; Grove `WASM::EventDispatcher::Registry`; Mountain `RPC::ReactorRPC::Observe::Registry` | Each is a typed name→handler table with product-specific lookup, replacement or lifecycle rules; a generic map wrapper would hide policy without removing duplication.                                                                                                       | `Composite`/`Factory` only if a typed registry contract with identical refusal and replacement semantics is proven across at least two Elements. |
| Queues / caches / state machines                                                                                                                                                                                                           | Air `DownloadManager::Queue`; Vine `Notification::Support::Queue`; Echo `Queue` (work-stealing scheduler); Mist `Resolver::Tokio::Cache`; Cache `PathCanon::Cache`; Mountain `ReplayRouter`                                                                                                                            | Product-specific ownership and lifetimes; Echo already is the generic scheduler and `Reactor` owns `Ring`/`ByteRing`/`RequestSlab`. No identical second implementation was proven.                                                                                           | Existing `Echo`/`Reactor` owners for scheduler and ring mechanics; keep the rest local.                                                          |
| Air indexing MIME classifier                                                                                                                                                                                                               | Air `Indexing::Process::ProcessContent::Detect::{DetectMIMEType,DetectMIMETypeFromContent}`                                                                                                                                                                                                                            | Classifies source languages (`text/x-rust`, `application/json+comments`, compound names) rather than HTTP `Content-Type`; merging it into `Hosted::MIME` would mix two policies and change index metadata.                                                                   | Keep in Air; if a second language classifier appears, give it its own substrate table separate from `Hosted::MIME`.                              |
| Air `RetryManager::CalculateRetryDelay` multiplier path                                                                                                                                                                                    | Air `Resilience::Retry::RetryManager::CalculateRetryDelay` (f64 multiplier + jitter), `CalculateAdaptiveRetryDelay` rate-limited branch                                                                                                                                                                                | Configurable multiplier/jitter policy and telemetry; only the fixed doubling (`ServerError`) was shifted to `Hosted::Backoff::Millis`.                                                                                                                                       | Keep with Air unless a second Element needs configurable exponential policy; then generalise `Hosted::Backoff` with an explicit multiplier.      |

## Verification

No build or test command was run in this pass (the workspace rebuild owns the
shared target trees). Every changed Rust file was parsed and formatted with
`rustfmt --edition 2024 --config skip_children=true`. Focused tests for the new
owners live in `Substrate/Hosted/Test/Primitives.rs`; the existing per-Element
tests (Cache MIME, Common retry delay, Grove encoding/glob, Mountain proxy
bypass and bundle plist, Rest cache vectors) remain the behavioural gates.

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
[ArchitectureDoc]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/Architecture.md
[ContainerCarrierAlgebraDoc]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/ContainerCarrierAlgebra.md
[RustInfrastructureDoc]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/RustInfrastructure.md
