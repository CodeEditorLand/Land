//! # Hosted::Digest::SHA512: SHA-512 digest of bytes
//!
//! ## Contract
//!
//! - `Fn(<Bytes>) -> String`: returns the lowercase SHA-512 hex digest of the
//!   given bytes (128 hex characters).
//! - `MUST` produce the same text for the same bytes on every call.
//!
//! ## Limits
//!
//! - One-shot only; streaming SHA-512 callers keep their own hasher and pass
//!   the result through `crate::Hex::Fn`.
//! - Hashing uses `sha2`; the digest is not keyed or salted.

use sha2::Digest as _;

/// Lowercase SHA-512 hex digest of `Bytes`.
pub fn Fn(Bytes: &[u8]) -> String {
	let Hash = sha2::Sha512::digest(Bytes);

	crate::Hex::Fn(&Hash)
}
