//! # Kernel::Identity::DigestBytes: SHA-256 of raw bytes
//!
//! ## Contract
//!
//! - `Fn(<Bytes>) -> Digest::IdentityDigest`: SHA-256 of raw bytes as lowercase
//!   hex.
//!
//! ## Limits
//!
//! - Hashes the bytes as given.

/// SHA-256 of raw bytes as lowercase hex.
pub fn Fn(Bytes: &[u8]) -> super::Digest::IdentityDigest {
	Hosted::Digest::Bytes::Fn(Bytes)
}
