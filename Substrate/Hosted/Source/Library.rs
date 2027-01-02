//! # Hosted: filesystem, JSON and Rust source helpers
//!
//! ## Contract
//!
//! - `Walk` owns sorted directory traversal (leaves `Files`, `FilesAny`,
//!   `FilesAnySkipping`, `FilesAnyResult`, `Entries`, `Directories`).
//! - `File` owns file reads, writes, copies and directory setup (leaves `Read`,
//!   `ReadOptional`, `Bytes`, `Write`, `WriteChanged`, `WriteChangedBytes`,
//!   `WriteAtomic`, `WriteAtomicBytes`, `WriteAtomicStream`, `Ensure`, `Clear`,
//!   `Copy`, `Canonical`, `ResolveMarked`).
//! - `File::Port` owns the one typed file-operation contract (`Request`,
//!   `Response`, `Error`, `Kind`, `Metadata`, `Entry`) with the `Local`,
//!   `Virtual` and `Remote` adapters, the asynchronous execution facet
//!   (`Async`) and the filtered watch scope (`Watch`).
//! - `Workspace` owns root Cargo workspace declarations (`Declaration`,
//!   `Parse`, `Read`) and the shared excluded-directory filter (`Exclude_List`,
//!   `Excludes`, `Excludes_Path`, `Element_Directories`) consumed by Element
//!   scanners, template writers and Exchange tests.
//! - `Escape` owns canonical HTML, XML, Rust-string and one-line record
//!   escaping (leaves `HTML` with `Entity`/`With_Apostrophe`, `Record`, `XML`,
//!   `Rust`).
//! - `HTML` owns structured HTML elements and prose escaping (`Tag`, `Attr`,
//!   `Text`, `Raw`, `Fragment`, `Escape`).
//! - `Hex` owns lowercase hex encoding (`Fn`) and whitespace-tolerant hex
//!   decoding (`Decode`).
//! - `Digest` owns SHA-256 file, byte, incremental stream and canonical row
//!   digests (`File`, `Bytes`, `Stream`, `Rows`), one-shot SHA-512 (`SHA512`),
//!   HMAC-SHA256 signing and verification (`HMAC`), FNV-1a 32/64-bit digests
//!   (`Fnv32`, `Fnv64`) and the SHA-256 shape validators (`Is_Valid` for either
//!   case, `Is_Canonical` for the lowercase spelling `Bytes` emits); it is the
//!   one digest and MAC owner for every Element and Substrate.
//! - `Identity` owns typed identifier newtypes (`RequestID`, `SessionID`,
//!   `RunID`, `CorrelationID`), UUID v4 minting (hyphenated and simple) and
//!   validation (`UUID`), OS-backed random bytes/hex (`Random`), a thread-safe
//!   monotonic `Counter` and the process-salted monotonic
//!   `CorrelationID::Next`; Elements call it instead of keeping local counters,
//!   salts or UUID formatting.
//! - `Derivation` owns the shared typed, content-addressed compile-time
//!   derivation engine (`Machine`, `Domain`, `Context`, `Key`, `Fingerprint`,
//!   `Outcome`, `Emission`, `Artifact`, `Certificate`, `Finding`, `Store` and
//!   `FileStore`): one callable path for generator, validator, build script and
//!   downstream Element, with in-memory memoization, optional persistent
//!   records and write-if-changed emission from the typed result.
//!   `Derivation::Incremental` is its opt-in (`LAND_DERIVER_CACHE=auto|verify`,
//!   default `off`) metadata-validated incremental fingerprint and file-digest
//!   cache: raw-byte key parity, bounded ordered worker pool, no repository
//!   writes (cache lives under the OS temp directory or an env override).
//! - `FactScan` owns the reusable content-addressed per-file fact-scan cache
//!   (`Configuration`, `Version`, `Key`, `Digest`, `Record`, `Store`, `Lock`,
//!   `Parallel`, `Stats`): opt-in environment configuration, executable-stamped
//!   collector versions, NUL-separated key material, generic identity
//!   envelopes, atomic sharded records, locked GC/clear, bounded rayon pools
//!   and typed scan counters. Fact producers (Rest, Maintain and future
//!   scanners) delegate to it instead of keeping local cache copies.
//! - `Scan` owns the one shared incremental file and directory scanner
//!   (`Options`, `Files`, `Cache`, `File`, `Tree`, `Size`, `Metrics`): filtered
//!   sorted walks, stamp-validated per-file digest/text/parsed-metadata reuse,
//!   directory fingerprint/manifest reuse behind `Hosted::Digest` and every
//!   Maintain collector, persistent parsed/directory records in the shared
//!   `Cache::Manager` family `collector-scan` when a collector binds its root,
//!   and typed cache decision counters; bounded and advisory.
//! - `Debounce` owns bounded latest-value keyed coalescing (`Coalescer`,
//!   `Options`, `Arm`, `Stats`, `Submit_Outcome`, `Tick_Outcome`,
//!   `Dispose_Outcome`) with generation-checked ticks and one owned Tokio timer
//!   (`Timer`); native targets only.
//! - `Watch` owns the shared filesystem-watch primitive (`Kind`, `Event`,
//!   `Ignore`, `Session`, `Adapter`, `Submit_Outcome`, `Tick_Outcome`):
//!   event-driven callback adaptation over `Debounce::Coalescer::Coalescer`, the shared
//!   default skip predicate, bounded backpressure and session-scoped disposal;
//!   native targets only.
//! - `Process` owns the child-command runner (`Specification`, `Cancellation`,
//!   `Run::{Await, Block}`, `Spawn::{Live, Detached}`, `Child`, `Outcome`,
//!   `Status`, `Capture`, `Output`, `Stdin`, `Error`, `Terminate::Tree`):
//!   bounded capture or streamed chunks, one total deadline, cancellation,
//!   process-tree kill and structured exit facts for one-shot runs, plus a live
//!   child handle with blocking/async pipes, PID, wait, tree kill and
//!   owned/detached lease lifecycle for long-lived and duplex children; native
//!   targets only, usable from both legacy and Reactor paths.
//! - `MIME` owns the one static extension-to-media-type table for HTTP
//!   `Content-Type` (`FromExtension` with `Bare`, `FromPath`, `FromURL`,
//!   `Bare`). Elements MUST NOT keep a local extension table; indexing/
//!   source-language classification is a different policy and stays with its
//!   owner as explicit override rows only.
//! - `Object` owns the per-object ownership ledger (`Registry`, `Key`, `Owner`,
//!   `Entry`, `Rejection`, `Dom`): one owner per stable `<family>:<id>` object,
//!   exclusive/upsert registration, owner-scoped update and disposal, unique
//!   DOM handle association and orphan DOM handle audit.
//! - `Backoff` owns pure exponential backoff arithmetic (`Exponential`,
//!   `Millis`) and the typed operation-class retry/budget ledger (`Policy`):
//!   bounded doubling with saturating overflow, nested retry clamping and no
//!   clock or sleep.
//! - `Boundary` owns the strict JSON boundary runtime (`Decode`, `Encode`,
//!   `Check`, `Record`, `Limit`, `Error`, `Scan`): typed error codes, byte and
//!   depth/node/collection limits, forbidden prototype keys and unknown-field
//!   policy shared by generated DTO checks and protocol handlers.
//! - Carrier/Container classification: `Cache`, `Process`, `Execution`,
//!   `Derivation`, `Scan`, `FactScan`, `Debounce`, `Watch`, `Persistence`,
//!   `Remap`, `Stage` and `File::Port` are shared operational primitives
//!   (mechanisms) around Containers, not Container fields; they own runtime
//!   state and typed rows. `Boundary::Descriptor::BoundaryDescriptor` is the
//!   one opt-in crossing descriptor row over the domain-neutral `Carrier` core,
//!   and `Template::Substitute` resolves `{{Name}}` holes as canonical
//!   `Carrier::Placeholder` rows (no local Placeholder type exists).
//! - Canonical Container rows (`Carrier::Container<Kind>` with `Container` and
//!   `Notice` aliases and `Into_Container`): `Certificate::{DigestRow, Stage,
//!   Invariant, Problem}` (`DigestRowKind` `CertificateDigestRow`, `StageKind`
//!   `CertificateStage`, `InvariantKind` `CertificateInvariant`, `ProblemKind`
//!   `CertificateProblem`), `Authorization::{Audit, Outcome, ManifestFacts}`
//!   (`AuditKind` `AuthorizationAudit`, `OutcomeKind` `AuthorizationOutcome`,
//!   `ManifestFactsKind` `AuthorizationManifestFacts`),
//!   `Derivation::{Certificate, Finding, Dependency, Artifact, Emitted}`
//!   (`CertificateKind` `Certificate`, `FindingKind` `Finding`,
//!   `DependencyKind` `DerivationDependency`, `ArtifactKind`
//!   `DerivationArtifact`, `EmittedKind` `DerivationEmitted`),
//!   `ErrorTaxonomy::{Entry, Failure}` (`Entry::Kind::Struct` `ErrorEntry`,
//!   `Failure::Kind::Struct` `Failure`), `Diagnostic::{Record, Correlation,
//!   Snapshot}` (`DiagnosticKind` `Diagnostic`, `CorrelationKind`
//!   `DiagnosticCorrelation`, `SnapshotKind` `DiagnosticSnapshot`) and
//!   `Stage::Record` (`StageRecordKind` `StageRecord`).
//! - Operational mechanism primitives and vocabularies (runtime state, handles,
//!   budgets, transport, descriptors and typed rows of mechanisms, not
//!   Container rows): `Cache::{Manager, Lock, Entry, Key, Limits, Policy,
//!   Layout, Metadata, Metrics, Bounded, Lease, Collect, Stats, Usage}`,
//!   `Process::{Specification::Specification, Child::Child, Outcome::Outcome, Status::Status, Capture::Capture, Stdin::Stdin, Output::Output,
//!   Error::Error}`, `Execution::{Worker, Topology, Lane, Metrics, Handle, Spawn,
//!   Recovery, BestEffort}`, `Derivation::{Machine, Context, FileStore, Key,
//!   Fingerprint, Stats, Outcome, Emission, Error, Incremental}`,
//!   `Stage::{Cache, Budget, Detail, Measured, Cache_Status, Why_Rebuilt}`,
//!   `Scan::{Options, Cache, Metrics}`, `FactScan::{Configuration, Record,
//!   Stats, Metrics, Lock}`, `Debounce::{Coalescer::Coalescer, Arm::Arm, Options::Options, Stats::Stats, Timer::Timer,
//!   Submit_Outcome::Submit_Outcome, Tick_Outcome::Tick_Outcome, Dispose_Outcome::Dispose_Outcome}`,
//!   `Watch::{Session::Session, Event::Event,
//!   Adapter, Kind::Kind, Submit_Outcome::Submit_Outcome, Tick_Outcome::Tick_Outcome}`, `Persistence::{Store,
//!   Record, Schema, Options, Error, Change}`, `Remap::{Layout, Entry, Project,
//!   Verified, StructuralProof, ...}`, `File::{Port, Writes::Transaction}`,
//!   `Object::{Registry, Key, Owner, Entry, Dom, Rejection}`, `Time::{Scope,
//!   Sleep, System_Clock, Manual_Clock, Snapshot, ...}`, `Platform::{Process,
//!   Memory}`, `Digest::{Stream, Rows, Fnv64}`, `Boundary::{Decode, Encode,
//!   Check, Record, Limit, Error, Scan}`, `Glob::{Compile, Cache}`,
//!   `Regex::{Compile, Cache}`, `Predicate::{Enum, Evaluation, Evaluate}`,
//!   `Backoff::{Policy, Counters, Governor}`, `Registration`, `Environment`,
//!   `SessionScope`, `FactSnapshot`, `ExtensionManifest`,
//!   `ExtensionCompatibility`, `Diagnostic::{Registry, Severity, Limits,
//!   MessageCatalog}`, `Authorization::{Policy, Requirement, Decision,
//!   UserConsent, SignatureTrust, ContentSecurityPolicy, WorkspaceSupport,
//!   PromptReason, DenyReason, ProfileCapability}`,
//!   `ErrorTaxonomy::Vocabulary::{Category, Severity, Shape}`,
//!   `Certificate::Authority` and the `Template`, `Markdown`, `Text`, `Code`,
//!   `HTML`, `URL`, `Hex`, `Escape`, `MIME`, `JSON`, `Map`, `Dictionary`,
//!   `Coverage`, `ExtHostRPC`, `Comparison`, `Line`, `Provenance`,
//!   `ProcessKind`, `SourceFamily`, `Stdio`, `Poison` and `Workspace` helpers.
//!   Every remaining public struct or enum in Hosted (manifest rows, snapshot
//!   rows, registry rows, catalog rows, metrics rows, descriptors, closed
//!   vocabularies and errors) is a mechanism value or vocabulary, not a
//!   Container row.
//! - `Cache` owns the shared content-addressed skip-cache mechanics (`Limits`,
//!   `Lock`, `Enabled`, `Clean`, `Collect_Sources`, `Valid_Path`,
//!   `Sweep_Temps`, `Bounded`): env-bounded limits, token-checked advisory
//!   lock, lexical path cleanup, Rust source collection, stale temp sweeping
//!   and the one bounded least-recently-used memo used by the Rest build cache,
//!   Eliminate emit cache, compiled Glob/Regex pattern caches and the
//!   derivation key memo.
//! - `Persistence` owns the one typed versioned record persistence layer
//!   (`Record`, `Migration`, `Options`, `Change`, `Error`, `Store`): schema and
//!   version envelope with legacy bare-map migration, atomic writes through
//!   `File::Writes::WriteAtomic`, corruption backups, shared per-path stores, coalesced
//!   debounced flush with generation ordering, and committed key-level change
//!   notifications.
//! - `Glob` owns the shared wildcard matchers (`Compile` linear-time tables,
//!   bounded `Cache`, `Escape`, `Match`, escape-aware `Match_Escaped`, and
//!   `**`-aware `Match_Segments`); `globset` callers with character classes or
//!   full shell syntax stay with `globset`.
//! - `Regex` owns bounded regular-expression compilation and the bounded
//!   precompiled pattern `Cache` (`Compile`, `Cache`, `Escape`, `Is_Match`,
//!   `Find`, `Replace_All`).
//! - `Template` owns deterministic generator rendering (`Mode`, `Escape`,
//!   `Substitute`, `Render`, `Certificate`, `Indent`).
//! - `JSON` owns JSON file reads and writes over `Tabular::Record::JSON`
//!   (leaves `Parse`, `Read`, `ReadOptional`, `Write`, `WriteText` and `Field`
//!   for string-field extraction from parsed values).
//! - `Coverage` owns `Coverage.json` observed-surface loading (leaves `Error`,
//!   `Canonical`, `Observed`, `ReadObserved`, `ObservedIn`).
//! - `Dictionary` owns `Dictionary.json` surface-set loading and validation
//!   (leaves `Error`, `Value`, `Surfaces`, `Checked`, `ReadChecked`,
//!   `ReadUnchecked`).
//! - `ExtHostRPC` owns `ExtHostRPC/<Shape>[/$<method>]` surface splitting and
//!   grouping by shape (leaves `Split`, `Group`).
//! - `Map` owns map-row reading, field access and exact-row filtering (leaves
//!   `Error`, `Read`, `Rows`, `Match`, `Field`, `Exact`, `Fields`).
//! - `Remap` owns the reusable keyed remap and reindex algebra: key and entry
//!   descriptors, checked layouts and dense views, structural witnesses and
//!   tokens, deterministic collision policy, grouping and folds, and the
//!   `Remap::Parallel` entry points over `Hosted::Execution::Rayon` with a
//!   `None`/wasm sequential fallback.
//! - `Code` owns Rust source rendering and const reading (`quote` + `syn`;
//!   leaves `Render`, `Pretty`, `Ident`, `EnvKey`, `EnvKeys`, `Const`,
//!   `Parse`).
//! - `Comparison` owns comparison-pair receipt metadata (`Pair`).
//! - `Markdown` owns markdown document composition (`Align`, `Table`, `Format`
//!   and leaves `Row`, `Rule`, `Attributes`, `Tag`, `Heading`, `Paragraph`,
//!   `Bullet`, `CodeBlock`, `FenceBody`, `Document`, `Escape`, `EscapePipe`,
//!   `InlineCode`, `Indent`, `Comment`).
//! - `Text` owns text composition and source splicing (`Builder` and leaves
//!   `Join`, `Splice`, `ReplaceCaseInsensitive`, `Next_Char`,
//!   `Starts_Ignore_ASCII_Case`, `Ends_Ignore_ASCII_Case`, `Flag`, `Truthy`).
//! - `URL` owns canonical URL and query-string assembly, VS Code-compatible
//!   percent encode/decode and file-path conversion (leaves `Build`,
//!   `Build_Reference`, `File`, `From_Path`, `FS_Path`, `Is_File`,
//!   `PercentDecode`, `PercentEncode`, `QueryEncode`, `Scheme`,
//!   `Split_File_Path`, `To_Path`, `Try_From_Path`).
//! - `Line` owns line-oriented output (`Join`, `End`, `Block`).
//! - `ProcessKind` owns event row process-kind classification (`Fn`).
//! - `SourceFamily` owns corroboration source-family classification and
//!   independence lineage checks (leaves `Family`, `Lineage`,
//!   `IndependentFamilies`, `Independent`).
//! - `Provenance` owns the generated-file banner spellings (`Line`,
//!   `Markdown`).
//! - `Predicate` owns the closed predicate grammar, its three-valued evaluation
//!   and the evaluator (`Enum`, `Evaluation`, `Evaluate`).
//! - `BuildVersion` owns the `Build_Version!` macro expanding `Identity` from
//!   `LAND_BUILD_IDENTITY` or `CARGO_PKG_VERSION`.
//! - `CLI_Main` owns the `CLI_Main!(CLI)` macro expanding the parse/run/exit
//!   `main` used by the CLI binaries.
//! - `CLI_Root` owns the `CLI_Root!` macro expanding the shared clap root
//!   parser scaffold (program name, about, version constant, optional author
//!   and one optional verb).
//! - `CLI_Version` owns the `CLI_Version!()` macro expanding the CLI module's
//!   `Identity` version constant through `Build_Version!`.
//! - `Path` re-exports `Spatial::Path` (`Slash`, `Relative`, `Relative_Or`,
//!   `Slug`, `Strip_Suffix`, `Module`, `Drive_End`, `Strip_Drive_Root`,
//!   `Native`, `Ignore_Case`, `Fold_Case`, `Normalize`) so every filesystem
//!   consumer shares one path-normalisation and compile-time platform-policy
//!   owner.
//! - `Stdio` owns best-effort standard stream writes and flushes (`Stderr`,
//!   `Stdout`, `Flush`, `Warn`) and the `BestEffort_Stderr!` /
//!   `BestEffort_Stdout!` macros.
//! - `Poison` owns recovering a guard from a poisoned standard mutex/rwlock
//!   (`Recover`), so one panicking holder cannot cascade into every later
//!   acquisition.
//! - `SessionScope::SessionScope` owns one generation-fenced typed set/map for ext-host
//!   session state (`Insert`/`Add`/`Get`/`Contains`/`Remove`/`Clear`/
//!   `Generation` plus `_At_Generation` fenced forms), replacing ad-hoc
//!   `OnceLock<Mutex<HashSet<...>>>` registries.
//! - `Authorization` owns the one typed authorization evaluator (`Policy`,
//!   `Requirement`, `Decision`, `PromptReason`, `DenyReason`, `Audit`,
//!   `Outcome`, `ManifestFacts`, `Decide`, `Evaluate`, `Permits`,
//!   `Read_Manifest`, `Workspace_Support`, `ContentSecurityPolicy::Detect`): it
//!   folds manifest permissions, profile capabilities, workspace trust, user
//!   consent, VSIX signature trust and webview CSP/Tauri capabilities into
//!   Allow/Prompt/Deny with a `Hosted::Diagnostic` audit record.
//! - `Diagnostic` owns the structured diagnostic primitive shared with
//!   `Element/Common/TypeScript/Function/RecordDiagnostic.ts`: stable `Code`
//!   registry, `Severity`, `Correlation` IDs, `Registry` with bounded counters
//!   and recent records, and canonical `Render_JSON` / `Render_Text` output.
//! - `ErrorTaxonomy` owns the one authored error-code taxonomy
//!   (`Entry::Table::Const`, `Lookup::{Find, Classify}`, `Failure`,
//!   `Boundary::{Map_Result, Map_Error}`) with its gRPC/HTTP/Tauri/RPC mappings
//!   and renders the generated Rust and TypeScript projections consumed by
//!   Common and every Element.
//! - `Platform` owns compile-time target identity and host primitives (`OS`,
//!   `Arch`, `Is_Windows`, `Is_MacOS`, `Is_Linux`, `Path_List_Separator`,
//!   `Exe_Suffix`), the one supported platform table and triple mapping
//!   (`Target`), the one SideCar-vendored Node runtime layout and scanner
//!   (`Node`), and the runtime compatibility helpers (`Path_Key`,
//!   `Retry_Lock`, `Replace`, `Release_Directory`, `Resolve_Alias`) so platform
//!   policy is read from one place. `Platform::Process` owns child process
//!   leases (Windows kill-on-close Job Objects, Unix process groups),
//!   cross-platform tree termination, verified stale-owner sweeps and the
//!   panic/exit release hook; `Platform::Memory` owns the one
//!   available-physical memory snapshot (`Available_Bytes`) that
//!   `Execution::Worker` sizes pools from.
//! - `Time` owns wall-clock epoch readings (`Now_Seconds`, `Now_Millis`,
//!   `Now_Micros`, `Now_Nanos`, `Unix_Millis`, `Unix_Nanos`) with one pre-epoch
//!   fallback, injectable clocks (`Clock`, `System_Clock`, `Manual_Clock`), the
//!   one typed cancellation/disposal scope tree (`Scope`, aliased
//!   `Cancellation`, with `Cancel_Reason`, `Cleanup_Guard` and `Scope_Snapshot`
//!   for parent/child propagation, injected-clock deadlines, typed reasons and
//!   exactly-once cleanup), cancellable sleep (`Sleep`) and UTC/fixed-offset
//!   local formatting (`Format`).
//!
//! ## Limits
//!
//! - No Element crate dependencies; Element-directory enumeration filters the
//!   root layout without naming any Element.
//! - `Home` is not part of this crate.

#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	clippy::single_match
)]

pub mod Code;

pub mod Authorization;

pub mod Certificate;

pub mod BuildVersion;

pub mod Backoff;

pub mod Boundary;

pub mod Cache;

pub mod CLI_Main;

pub mod CLI_Root;

pub mod CLI_Version;

pub mod Comparison;

pub mod Coverage;

pub mod Dictionary;

pub mod Digest;

pub mod Derivation;

pub mod Diagnostic;

#[cfg(not(target_family = "wasm"))]
pub mod Debounce;

#[cfg(not(target_family = "wasm"))]
pub mod Watch;

pub mod ErrorTaxonomy;

pub mod Escape;

#[cfg(not(target_family = "wasm"))]
pub mod Execution;

pub mod ExtHostRPC;

pub mod ExtensionManifest;

pub mod ExtensionCompatibility;

pub mod Environment;

pub mod FactSnapshot;

pub mod FactScan;

pub mod File;

pub mod Glob;

pub mod Regex;

pub mod Remap;

pub mod HTML;

pub mod Hex;

pub mod Identity;

pub mod JSON;

pub mod Map;

pub mod MIME;

pub mod Object;

pub mod Registration;

pub mod Markdown;

pub mod Line;

#[cfg(not(target_family = "wasm"))]
pub mod Process;

pub mod ProcessKind;

pub mod Predicate;

#[cfg(not(target_family = "wasm"))]
pub mod Persistence;

pub mod Poison;

pub mod Platform;

pub mod SourceFamily;

pub mod Stdio;

pub mod Store_Path;

pub mod Stage;

pub mod Provenance;

pub mod Scan;

pub mod Text;

pub mod Template;

pub mod Time;

pub mod URL;

pub mod Walk;

pub mod Workspace;

pub mod SessionScope;

pub use Spatial::Path;
