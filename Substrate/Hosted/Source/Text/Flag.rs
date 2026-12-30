//! # Hosted::Text::Flag: parse one boolean switch token
//!
//! ## Contract
//!
//! - `Parse(<Text>) -> Option<bool>`: trims surrounding whitespace and folds
//!   ASCII case; `true`/`1`/`on`/`yes` are `Some(true)`, `false`/`0`/`off`/`no`
//!   are `Some(false)`, anything else is `None`.
//!
//! ## Limits
//!
//! - Does not accept arbitrary non-empty text as truth: a typo or an empty
//!   string is `None`.

/// Parses one boolean switch token, returning `None` when it is not a
/// recognised truth or falsehood.
pub fn Parse(Value:&str) -> Option<bool> {

	match Value.trim().to_ascii_lowercase().as_str() {
		"true" | "1" | "on" | "yes" => Some(true),

		"false" | "0" | "off" | "no" => Some(false),

		_ => None,
	}
}
