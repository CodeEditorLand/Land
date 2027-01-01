//! # Identity::Digest::Fn: the digest of one byte slice
//!
//! ## Contract
//!
//! - `Type::Fn(&[u8]) -> Type`: hash the bytes through the shared
//!   `Hosted::Digest::Bytes::Fn` (SHA-256, lowercase hexadecimal).
//!
//! ## Limits
//!
//! - Does not accept text or a prefix; callers pass raw bytes.

impl IdentityDigest {
	/// The digest of these bytes: SHA-256, lowercase hexadecimal.
	pub fn Fn(Bytes: &[u8]) -> IdentityDigest {
		IdentityDigest(Hosted::Digest::Bytes::Fn(Bytes))
	}
}

use super::IdentityDigest;
