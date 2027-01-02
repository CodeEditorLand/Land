//! # Hosted::Test::Scan: shared incremental scanner cache correctness
//!
//! ## Contract
//!
//! - `Scan::File` caches per-file digest, text and parsed metadata keyed by the
//!   file stamp; `Scan::File::Digest` equals `Hosted::Digest::Bytes` over the
//!   raw bytes and `Hosted::Digest::File`, its text and parsed caches
//!   invalidate on change, and a large multi-chunk file and an empty file
//!   digest through the streaming `Hosted::Digest::Stream::Read` path with the
//!   same digest and byte length. `Scan::File::Digest_With`/`Digest_For_Root`
//!   is the one persistent-policy digest engine (namespace `derivation-digest`,
//!   reuse across a process memo clear, changed-file invalidation, `Verify`
//!   repair and raw error parity) and `Hosted::Scan::Stamp::Read` is the one
//!   metadata stamp owner behind the `Derivation::Incremental::Stamp` alias.
//! - `Scan::Tree::Directory` equals the canonical sorted manifest digest and
//!   `Hosted::Digest::Tree::Directory`; an unchanged tree returns the same
//!   digest, a changed file changes it, a removed file changes it, and a cold
//!   cache recomputes the same digest. `Scan::Tree::{Glob, Fingerprint_Of}` and
//!   `Scan::Size::Bytes` cover glob matches, tree fingerprints and byte sums.
//! - `Scan::Files` applies extension, suffix, skip-directory and skip-file
//!   filters in deterministic sorted order.
//! - `Scan::Cache` binds, rebinds and unbinds one workspace root; parsed
//!   metadata and directory manifests persist across a process-cache clear,
//!   corrupt persisted rows heal on read, explicit invalidation and collection
//!   evict stale, invalid, corrupt and expired rows with metrics, and foreign
//!   namespaces and unknown scan producers survive collection.
//! - `Scan::Metrics::Reset` zeroes every scan counter.
//!
//! ## Limits
//!
//! - Temporary trees under the system temp directory; symlink, permission and
//!   non-UTF-8 name edge cases are not covered.
//!
//! Schema index: declares the category modules `Cache`, `File`, `Files`,
//! `Harness`, `Metrics` and `Tree`; each leaf owns one test.

#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals)]

#[path = "Scan/Cache.rs"]
pub mod Cache;

#[path = "Scan/File.rs"]
pub mod File;

#[path = "Scan/Files.rs"]
pub mod Files;

#[path = "Scan/Harness.rs"]
pub mod Harness;

#[path = "Scan/Metrics.rs"]
pub mod Metrics;

#[path = "Scan/Tree.rs"]
pub mod Tree;

mod Support;
