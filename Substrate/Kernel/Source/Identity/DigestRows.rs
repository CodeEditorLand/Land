//! # Kernel::Identity::DigestRows: canonical row digest
//!
//! ## Contract
//!
//! - `Fn(<Rows>) -> Digest::IdentityDigest`: SHA-256 over `(key, bytes)` pairs
//!   sorted by key: the canonical row digest; delegates to
//!   `Hosted::Digest::Rows` so one owner implements the canonical row-digest
//!   material.
//!
//! ## Limits
//!
//! - Sorts by key; no canonicalisation of keys or bytes.

/// SHA-256 over `(key, bytes)` pairs sorted by key: the canonical row digest.
pub fn Fn(Rows: Vec<(String, Vec<u8>)>) -> super::Digest::IdentityDigest {
	Hosted::Digest::Rows::Fn(&Rows)
}
