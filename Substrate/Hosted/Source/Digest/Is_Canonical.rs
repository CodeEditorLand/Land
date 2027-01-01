//! # Hosted::Digest::Is_Canonical: whether text spells a canonical SHA-256 digest
//!
//! ## Contract
//!
//! - `Fn(<Value>) -> bool`: true exactly when `<Value>` is 64 ASCII hexadecimal
//!   characters with lowercase `a`..`f` only (the spelling `super::Bytes::Fn`
//!   emits).
//! - `MUST` reject uppercase hex, non-ASCII, shorter, longer and empty text.
//!
//! ## Limits
//!
//! - Shape check only: it does not hash anything. Inputs supplied by a user
//!   that may use either case use `super::Is_Valid::Fn` instead.

/// Whether `Value` is a 64-character lowercase hexadecimal SHA-256 digest.
pub fn Fn(Value: &str) -> bool {
	Value.len() == 64
		&& Value
			.bytes()
			.all(|Byte| Byte.is_ascii_digit() || (b'a'..=b'f').contains(&Byte))
}
