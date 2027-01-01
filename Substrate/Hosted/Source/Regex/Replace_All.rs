//! # Hosted::Regex::Replace_All: cached replacement
//!
//! ## Contract
//!
//! - `Fn(<Pattern>, <Text>, <Replacement>) -> String`: replaces every match
//!   using the `regex` crate's `$1`/`${name}` capture syntax; an invalid or
//!   oversized pattern returns `<Text>` unchanged.
//!
//! ## Limits
//!
//! - Literal `$` in the replacement must be written `$$`.

/// Replaces every match of `Pattern` in `Text` with `Replacement`.
pub fn Fn(Pattern: &str, Text: &str, Replacement: &str) -> String {
	match super::Cache::Fn(Pattern) {
		Ok(Compiled) => Compiled.replace_all(Text, Replacement).into_owned(),

		Err(_) => Text.to_string(),
	}
}
