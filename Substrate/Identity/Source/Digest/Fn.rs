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

impl Type {
	/// The digest of these bytes: SHA-256, lowercase hexadecimal.
	pub fn Fn(Bytes:&[u8]) -> Type {
		Type(Hosted::Digest::Bytes::Fn(Bytes))
	}
}

use super::Type;
