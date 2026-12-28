//! # LibraryStore::Derived::Digest: the canonical derived-row digest and its algorithm tag
//!
//! ## Contract
//!
//! - `Rows` MUST compute SHA-256 over the sorted `(key, encoded row)` pairs,
//!   hashing key, NUL, bytes and newline per row (`Operational::Seal::
//!   Digest_Rows`).
//! - `Algorithm` MUST be the tag written as `DigestAlgorithm` in derived
//!   metadata; a reader MUST accept a metadata row without the tag (legacy) and
//!   MUST refuse an unknown tag.
//!
//! ## Limits
//!
//! - Pure digest computation; metadata writing and verification live in
//!   `Derived::Publish` and `Derived::Read`.

/// The digest algorithm tag written to derived metadata.
pub const Algorithm:&str = "Land.Derived.Digest/1";

/// The canonical digest over encoded `(key, bytes)` rows.
pub fn Rows(Encoded:&[(String, Vec<u8>)]) -> String {

	Operational::Seal::Digest_Rows::Fn(Encoded.to_vec())
}
