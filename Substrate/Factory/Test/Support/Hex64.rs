//! # Factory::Test::Support::Hex64: lowercase 64-character digest predicate
//!
//! ## Contract
//!
//! - `Fn(<Value>) -> bool` is true only for 64 lowercase ASCII hex digits.

/// Whether the value is 64 lowercase ASCII hex digits.
pub fn Fn(Value: &str) -> bool {
	Value.len() == 64
		&& Value
			.chars()
			.all(|Each| Each.is_ascii_hexdigit() && !Each.is_ascii_uppercase())
}
