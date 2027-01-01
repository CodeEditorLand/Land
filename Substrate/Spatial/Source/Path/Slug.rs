//! # Spatial::Path::Slug: replace listed characters with `_`
//!
//! ## Contract
//!
//! - `Fn(<Text>, <Replace>) -> String` MUST replace every character in
//!   `Replace` with `_`.
//!
//! ## Limits
//!
//! - An empty replace set returns the text unchanged.

/// Replaces every character in `Replace` with `_`.
pub fn Fn(Text: &str, Replace: &[char]) -> String {
	if Replace.is_empty() {
		return Text.to_string();
	}

	Text.replace(Replace, "_")
}
