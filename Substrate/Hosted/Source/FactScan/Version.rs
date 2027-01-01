//! # Hosted::FactScan::Version: the semantic version every key carries
//!
//! ## Contract
//!
//! - `Fn(Collector_Version, Codec_Version) -> String`:
//!   `<Schema>|<Collector_Version>|<Codec_Version>`.
//! - `MUST` be purely semantic: the record schema tag
//!   (`Hosted::FactScan::Schema`), the producer's collector version and the
//!   producer's payload codec version. It `MUST NOT` read the running
//!   executable's size or modification time, the package version or any other
//!   build stamp, so rebuilding a producer with unchanged extraction semantics
//!   keeps every existing cache key and record valid (a warm cache survives
//!   binary rebuilds).
//! - The producer bumps `Collector_Version` when its collectors, symbol
//!   pre-pass or parser facade change what a file contributes, and bumps
//!   `Codec_Version` when its payload codec or payload shape changes; a schema
//!   change bumps `Hosted::FactScan::Schema`. Any bump changes every key and
//!   envelope `Version`, so old records miss and the bounded prune evicts the
//!   stale generation.
//!
//! ## Limits
//!
//! - The version trusts the producer's bump discipline: a semantic change
//!   without a bump is not detected.
//! - The version is a key and envelope field only; it does not describe the
//!   running build and cannot be used to compare binaries.

/// The semantic version: schema tag, collector version and payload codec
/// version.
pub fn Fn(Collector_Version: &str, Codec_Version: &str) -> String {
	format!("{}|{Collector_Version}|{Codec_Version}", super::Schema)
}
