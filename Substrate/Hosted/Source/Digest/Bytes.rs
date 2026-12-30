//! # Hosted::Digest::Bytes: SHA-256 digest of bytes
//!
//! ## Contract
//!
//! - `Fn(<Bytes>) -> String`: returns the lowercase SHA-256 hex digest of the
//!   given bytes.
//! - `MUST` produce the same text for the same bytes on every call.
//!
//! ## Limits
//!
//! - Hashing uses `sha2`; the digest is not keyed or salted.

use sha2::Digest as _;

/// Lowercase SHA-256 hex digest of `Bytes`.
pub fn Fn(Bytes:&[u8]) -> String {

	let Hash = sha2::Sha256::digest(Bytes);

	crate::Hex::Fn(&Hash)
}
