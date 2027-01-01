//! # Factory::Declaration::Unquote: strip declaration literal quotes
//!
//! ## Contract
//!
//! - `Fn(<Value>) -> String`: strips one pair of surrounding quotes from a
//!   declaration literal.
//!
//! ## Limits
//!
//! - Trims outer whitespace; a literal without both quotes is returned trimmed.

/// Strip one pair of surrounding quotes from a declaration literal.
pub(super) fn Fn(Value: &str) -> String {
	let Trimmed = Value.trim();

	match Trimmed.strip_prefix('"').and_then(|Each| Each.strip_suffix('"')) {
		Some(Inner) => Inner.to_string(),

		None => Trimmed.to_string(),
	}
}
