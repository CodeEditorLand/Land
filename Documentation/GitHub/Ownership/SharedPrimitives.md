# Shared primitives ownership map

This page is the canonical owner index for domain-neutral primitives that were
previously duplicated inside Elements. It complements the per-crate contracts in
each `Source/Library.rs`: the contract states what the owner guarantees, and
this page states which owner an Element must call instead of re-implementing a
mechanism locally.

Related: [Architecture](../Architecture.md),
[Rust Infrastructure](../RustInfrastructure.md), and the per-crate contract in
`Substrate/Hosted/Source/Library.rs`.

## Rules

- **One owner per mechanism.** Extend the owner listed below; do not add a
  second local table, hash loop, backoff formula, wildcard matcher or escaper
  inside an Element.
- **Substrates never import Elements.** Every owner below lives in
  `Substrate/Hosted` and depends only on `Spatial` plus external crates.
- **Prefer static tables and pure functions.** `Hosted::MIME::FromExtension` is
  a `const` row table scanned without allocation; `Hosted::Glob::Match` and
  `Hosted::Backoff` are pure; nothing builds a runtime map or spawns work.
- **Callers keep policy.** Fallback values (`application/octet-stream` vs
  `None`), error prefixes, jitter, retry budgets, sleeps and telemetry stay with
  the Element. Only the shared decision moves.
- **Defensive by construction.** Shared functions are total: no panic on unknown
  extensions, malformed hex, huge attempt counts or empty patterns.

## Canonical owners

| Capability | Canonical owner | Migrated former owners | Notes | |
---------------------------------------------- |
-----------------------------------------------------------------------------------------------------------
|
-------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------
|
------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------
|
---------------------------------------------------------------------------------------------------------
| | SHA-256 over bytes and files | `Hosted::Digest::Bytes::Fn`,
`Hosted::Digest::File::Fn` | Rest `Build::Cache::Hash` (hand-rolled SHA-256),
Mountain `Build::Reactor::Digest` (hand-rolled SHA-256) | `sha2` lives only in
Hosted. Rest keeps only `Hash::Digest` as a cache-key call site; Mountain keeps
only the reactor format tag and transpiler input. | | SHA-256 shape validators |
`Hosted::Digest::Is_Canonical::Fn` (64 lowercase hex),
`Hosted::Digest::Is_Valid::Fn` (64 hex, either case) | Removed local `Is_Digest`
definitions and call sites in Rest `Build::Cache`, Maintain
`Bundle::Cache::Marker` + `Outputs`, Maintain `SettleRegistries::Reactor` + its
tests, Mountain `Build::Reactor::Manifest`; Mountain Gallery `Is_SHA256_Hex` and
Mountain `ExtensionInstall::Expected_Checksum` now delegate | Validators are
shape checks only; they never hash. User-supplied digests use `Is_Valid`, stored
canonical digests use `Is_Canonical`. No wrapper named `Is_Digest` remains in
Element crates. | | Lowercase hex encoding | `Hosted::Hex::Fn` | Grove
`Workspace::Support::Encoding::HexEncode` | Existing Water/Maintain callers
already delegated here. | | Hexadecimal decoding | `Hosted::Hex::Decode::Fn` |
Grove `Workspace::Support::Encoding::HexDecode` | Whitespace is ignored; odd
digit counts and non-hex characters are refused with descriptive errors. Grove
maps the error to its `workspace.encode:` prefix. | | HTTP media types
(`Content-Type`) | `Hosted::MIME::FromExtension::Fn`, `FromPath::Fn`,
`FromURL::Fn`, `Bare::Fn` | Cache `AssetMemoryMap::MIMEFromExtension`, Rest
`HTTP::MIME`, Mountain `Scheme::MIMEFromExtension`, Mountain
`LocalhostPlugin::MIMEFromURL` | One `const ROWS` table in
`Hosted::MIME::FromExtension`. Elements keep only their fallback
(`application/octet-stream` or `None`) and, for Mountain's scheme handler, the
bare-type view. Source-language classification for indexing (Air
`Indexing::...::DetectMIMEType`, `text/x-rust` and similar) is a different
policy and stays with Air. | | Exponential backoff arithmetic |
`Hosted::Backoff::Exponential::Fn` (Duration), `Hosted::Backoff::Millis::Fn`
(u64 ms) | Common `Transport::Message::Config::EffectiveRetryDelay` (base
doubling), Air `Utility::CalculateBackoffDelay`, Air
`RetryManager::CalculateAdaptiveRetryDelay` (`ServerError` arm), Air
`DownloadFileWithRetry`, Air `ConfigHotReload::Reload`, Air
`UpdateManager::FetchUpdateInfo`, Vine `ConnectToSideCar`, Mountain
`MonitorCocoonHealthTask::CheckOnce` | Bounded doubling with saturating overflow
and a 30-bit shift cap. Jitter, retry budgets, sleeps, error classification and
telemetry stay with each caller. | | `*` / `?` wildcard matching |
`Hosted::Glob::Match::Fn` | Grove `LanguageSurface::Languages::GlobMatch`,
Mountain `Proxy_Bypass::Glob_Matches` | Whole-text Unicode match; `*` is any run
and `?` is one character. `globset` callers that need character classes or path
semantics (Maintain `CLI::Eliminate::Process::Glob`) stay on `globset`. | | HTML
escaping | `Hosted::Escape::HTML::Fn` | Maintain `Manual::Render::Escape_Attr` |
Escapes `&`, `<`, `>`, `"`; leaves `'` alone. | | XML escaping |
`Hosted::Escape::XML::Fn` | Mountain `HostMisc::Platform::XML_Escape`, Mountain
`BundleInfoPlist::XML_Escape` | Escapes the five predefined XML entities
including `'`. | | Boolean switch tokens / environment truthiness |
`Hosted::Text::Flag::Parse`, `Hosted::Text::Truthy::Fn` | (already canonical;
used by Common, Air, Grove, Mountain, Mist, Rest, Vine) | Do not add local
`"true"                                                                                                                                                                                                                                                                                                                         | "1"`parsing;
use`Flag`when a typo must be refused and`Truthy` for permissive
environment/config switches. | | Path normalisation | `Hosted::Path` (re-export
of `Spatial::Path`) | (already canonical) | Do not add local separator, slug,
relative or strip-suffix helpers. |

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

| Candidate                                                                                                                                                                                                                                  | Current location(s)                                                                                                                                                                                                                                                                          | Why deferred                                                                                                                                                                                                                                                                 | Recommended future owner                                                                                                                         |
| ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------ |
| Token-bucket rate limiting                                                                                                                                                                                                                 | Air `Security::RateLimit::{RateLimiter,TokenBucket}` (per-IP/per-client request buckets) and Air `Downloader::RateLimit::TokenBucket` (byte bandwidth bucket)                                                                                                                                | Two different bucket policies (request count vs bytes, blocking `consume` vs try-consume) and only one Element consumes both; unifying them changes throttling behaviour.                                                                                                    | `Hosted` or `Reactor` pure token-bucket core after a behavioural gate; Air keeps policy.                                                         |
| Full retry policy / error classification / budget / broadcast                                                                                                                                                                              | Air `Resilience::Retry::{RetryPolicy,RetryBudget,RetryManager,RetryEvent}`                                                                                                                                                                                                                   | Carries Air-specific telemetry (`broadcast` events, `dev_log`, error classification map) and known documented limits (NaN jitter, unordered classification). Only the doubling arithmetic was moved.                                                                         | Split a pure `RetryPolicy`/backoff value into `Reactor` or `Hosted`; keep telemetry and budgets with Air.                                        |
| Duplicate fixed-backoff policy inside Reactor                                                                                                                                                                                              | `Substrate/Reactor/Source/Operation/RetryPolicy.rs` and `Substrate/Reactor/Source/BestEffort/RetryPolicy.rs`                                                                                                                                                                                 | Same clamp and fixed backoff, but `Operation::RetryPolicy` additionally implements `AttemptPolicy` and carries `best_effort`; merging changes a public Reactor API.                                                                                                          | Consolidate inside `Reactor` (one policy type, `BestEffort` as a thin view) with its existing tests.                                             |
| Remaining Air `Utility` helpers (`FormatBytes`, `ParseDurationToMillis`, `SanitizeForLogging`, `ValidateFilePath`, `ValidateURL`, `ValidatePort`, `ValidateStringLength`, `CurrentTimestamp*`, `TimestampToISO8601`, `GenerateRequestID*`) | `Element/Air/Configuration/Source/Library.rs` inline `Utility` module                                                                                                                                                                                                                        | No second consumer found in the current tree for these exact shapes; `SanitizeForLogging` panics on a non-UTF-8-boundary `MaxLength` and `ParseDurationToMillis` returns `AirError::Internal`. Extracting now would be speculative and needs a defensive API decision first. | `Hosted::Text`/`Hosted::Time` once a second Element needs the same shape; fix the boundary/panic and error mapping at extraction time.           |
| Single-line / path-field validators                                                                                                                                                                                                        | Rest `Build::Cache::Valid_Path`, Maintain `Bundle::Cache::Marker::Valid_Path`, Maintain `SettleRegistries::Reactor::Valid_Name`                                                                                                                                                              | Small and similar but each encodes a different record grammar (TSV field vs bundle marker vs registry name); only two or three sites each.                                                                                                                                   | Revisit if a third identical grammar appears; otherwise keep with the record owner.                                                              |
| Generic registries / handler maps                                                                                                                                                                                                          | Maintain `Template::Registry`, `Policy::Registry`, `Codegen::Sync::Registry`, `Console::Dispatch::Reduce::Registry`, `Derive::*::Registry`; Vine `Multiplexer::Registry`; Mist `WebSocket::Registry`; Grove `WASM::EventDispatcher::Registry`; Mountain `RPC::ReactorRPC::Observe::Registry` | Each is a typed name→handler table with product-specific lookup, replacement or lifecycle rules; a generic map wrapper would hide policy without removing duplication.                                                                                                       | `Composite`/`Factory` only if a typed registry contract with identical refusal and replacement semantics is proven across at least two Elements. |
| Queues / caches / state machines                                                                                                                                                                                                           | Air `DownloadManager::Queue`; Vine `Notification::Support::Queue`; Echo `Queue` (work-stealing scheduler); Water `Events::Ring`; Mist `Resolver::Tokio::Cache`; Cache `PathCanon::Cache`; Mountain `ReplayRouter`                                                                            | Product-specific ownership and lifetimes; Echo already is the generic scheduler and `Reactor` owns `Ring`/`ByteRing`/`RequestSlab`. No identical second implementation was proven.                                                                                           | Existing `Echo`/`Reactor` owners for scheduler and ring mechanics; keep the rest local.                                                          |
| Air indexing MIME classifier                                                                                                                                                                                                               | Air `Indexing::Process::ProcessContent::Detect::{DetectMIMEType,DetectMIMETypeFromContent}`                                                                                                                                                                                                  | Classifies source languages (`text/x-rust`, `application/json+comments`, compound names) rather than HTTP `Content-Type`; merging it into `Hosted::MIME` would mix two policies and change index metadata.                                                                   | Keep in Air; if a second language classifier appears, give it its own substrate table separate from `Hosted::MIME`.                              |
| Reactor duplicate `RetryPolicy` and `Air::RetryManager::CalculateRetryDelay` multiplier path                                                                                                                                               | Air `Resilience::Retry::RetryManager::CalculateRetryDelay` (f64 multiplier + jitter), `CalculateAdaptiveRetryDelay` rate-limited branch                                                                                                                                                      | Configurable multiplier/jitter policy and telemetry; only the fixed doubling (`ServerError`) was shifted to `Hosted::Backoff::Millis`.                                                                                                                                       | Keep with Air unless a second Element needs configurable exponential policy; then generalise `Hosted::Backoff` with an explicit multiplier.      |

## Verification

No build or test command was run in this pass (the workspace rebuild owns the
shared target trees). Every changed Rust file was parsed and formatted with
`rustfmt --edition 2024 --config skip_children=true`. Focused tests for the new
owners live in `Substrate/Hosted/Test/Primitives.rs`; the existing per-Element
tests (Cache MIME, Common retry delay, Grove encoding/glob, Mountain proxy
bypass and bundle plist, Rest cache vectors) remain the behavioural gates.
