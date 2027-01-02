//! # Hosted::Scan: shared incremental file and directory scanner
//!
//! ## Contract
//!
//! - One recursive scanner owner for every Maintain collector, gate and digest
//!   walk: `Files` lists sorted files under filters (`Options`), `File` caches
//!   per-file digest, UTF-8 text and parsed metadata keyed by the shared
//!   metadata `Stamp`, `Tree` reuses per-file digests and directory manifests
//!   with exact `Hosted::Digest::Tree` semantics, and `Size` measures a file or
//!   tree.
//! - `Stamp` is the one metadata trust stamp (`Size`, modified/change/created
//!   times, file identity, volume and attributes) and OS metadata reader
//!   (`Stamp::Read`) consumed by `File`, `Tree`, `Cache` and the derivation
//!   fingerprint signature; `Hosted::Derivation::Incremental::Stamp` is a
//!   retained thin alias for the existing anchor ID.
//! - `File::{Digest, Digest_With, Digest_For_Root}` is the one
//!   metadata-validated file-digest engine: `Digest` is the process stamp cache
//!   path, `Digest_With` takes an optional persistent policy (mode `Off`/`Auto`/
//!   `Verify` and cache root, records in shared-cache namespace
//!   `derivation-digest` under schema `land.derivation-digest-cache/1`), and
//!   `Digest_For_Root` applies the shared `Cache::Layout::Kind::Scan` family
//!   root when the shared cache is enabled and the process cache otherwise;
//!   all return the same `(SHA256, Bytes)` and I/O error contract.
//! - `Cache` is one bounded process-local cache (files, directories, parsed
//!   metadata) plus the bound persistent shared cache (`Hosted::Cache::Manager`
//!   namespace `collector-scan`, `LAND_SCAN_CACHE_*` limits): parsed metadata
//!   and directory manifests persist across runs when a collector calls
//!   `Cache::Bind(Root)`; a changed file stamp invalidates only that file's
//!   parsed row and a changed directory fingerprint only that directory's
//!   manifest. `Cache::Collect` is the bounded stale-entry GC (removed/changed
//!   files, stale directory manifests, shared manager size/age/count bounds and
//!   corruption removal) and `Cache::{Invalidate_Path,Invalidate_Prefix}` drop
//!   records for changed cross-owner inputs (Registry, Ownership,
//!   WorkspaceTopology, templates, configuration). `Metrics` counts every
//!   file/text/parsed/directory process and persistent hit, miss, write, error
//!   and GC pass/eviction/kept/error decision.
//! - A cached record is reused only when the path's `Stamp` (`Size`, modified
//!   time, change time, identity and attributes from
//!   `Hosted::Scan::Stamp`) is identical and trusted; a
//!   changed, removed or untrusted path is recomputed from disk. A directory
//!   digest is reused when every file row's relative path and `Stamp` are
//!   unchanged, and otherwise only changed files are re-hashed.
//! - `Hosted::Digest::{File, Tree}` and `Hosted::Certificate` delegate here, so
//!   every digest text and manifest byte stays identical to the raw
//!   `Hosted::Digest::Bytes` path; the directory manifest rows remain sorted
//!   `<relative-path> NUL <file-sha256> LF`.
//! - `MUST` keep scan order deterministic: depth-first, entries sorted by file
//!   name, directories pruned by the caller's filter; directory manifests are
//!   aggregated strictly in sorted relative-path order regardless of workers.
//! - `MUST` treat every cache read as advisory: a corrupt or stale record is a
//!   miss and a failed read is returned or skipped by the caller's error
//!   policy.
//! - `Policies::Policy` / `Policies::Extension_Policy`: named skip-directory
//!   and file-extension policies shared by the scanner, SourceInventory,
//!   validators and digest walks; callers select a policy instead of copying
//!   directory-name or extension/suffix lists (extension policies keep their
//!   exact dotted-suffix or bare-extension representation and scan purpose).
//!
//! ## Limits
//!
//! - Process-local only: a new process starts with an empty cache; persistent
//!   scan records live in the bound `collector-scan` family, persistent
//!   derivation digests stay with the `File::Digest_With`/`Digest_For_Root`
//!   policy driven by the opt-in `Hosted::Derivation::Incremental` gate and
//!   Rest fact records stay with `Hosted::FactScan`/`Store::Cache`.
//! - Reuse trusts the filesystem metadata change signals of `Stamp`; use
//!   `Derivation::Incremental` `verify` mode for untrusted trees.
//! - A directory fingerprint still stats every regular file to detect content
//!   changes; it skips reading and hashing unchanged files and reuses the
//!   cached directory digest/manifest without re-encoding it.
//!
//! Because: collectors duplicated recursive walkers and re-read/re-hashed the
//! same files per collector and per run; one scanner owns the walk, the stamp
//! cache, the parsed metadata and the directory-digest reuse.

pub mod Cache;

pub mod File;

pub mod Files;

pub mod Metrics;

pub mod Options;

pub mod Policies;

pub use Policies::{Extension_Policy, Policy};

pub mod Size;

pub mod Stamp;

pub mod Tree;
