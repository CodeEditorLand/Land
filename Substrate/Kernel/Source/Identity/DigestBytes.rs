//! # Kernel::Identity::DigestBytes: SHA-256 of raw bytes
//!
//! ## Contract
//!
//! - `Fn(<Bytes>) -> Digest::Type`: SHA-256 of raw bytes as lowercase hex.
//!
//! ## Limits
//!
//! - Hashes the bytes as given.

use sha2::Digest as _;

/// SHA-256 of raw bytes as lowercase hex.
pub fn Fn(Bytes:&[u8]) -> super::Digest::Type {
	super::Hex::Fn(&sha2::Sha256::digest(Bytes))
}
