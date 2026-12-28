//! # Hosted::Digest::Is_Valid: whether text spells a SHA-256 hex digest
//!
//! ## Contract
//!
//! - `Fn(<Value>) -> bool`: true exactly when `<Value>` is 64 ASCII hexadecimal
//!   characters, in either letter case.
//! - `MUST` be total: non-ASCII, shorter, longer and empty text are `false`.
//!
//! ## Limits
//!
//! - Shape check only: it does not hash anything or verify a file's content.
//! - A stored digest that must be canonical lowercase uses
//!   `super::Is_Canonical::Fn` instead.

/// Whether `Value` is a 64-character hexadecimal SHA-256 spelling.
pub fn Fn(Value:&str) -> bool {

	Value.len() == 64 && Value.bytes().all(|Byte| Byte.is_ascii_hexdigit())
}
