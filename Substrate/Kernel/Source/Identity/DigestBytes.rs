//! # Kernel::Identity::DigestBytes: SHA-256 of raw bytes
//!
//! ## Contract
//!
//! - `Fn(<Bytes>) -> Digest::Type`: SHA-256 of raw bytes as lowercase hex.
//!
//! ## Limits
//!
//! - Hashes the bytes as given.

/// SHA-256 of raw bytes as lowercase hex.
pub fn Fn(Bytes:&[u8]) -> super::Digest::Type {

	super::Hex::Fn(&sha2::Sha256::digest(Bytes))
}

use sha2::Digest as _;
