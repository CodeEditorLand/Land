//! # Hosted::Regex::Is_Match: cached whole-search predicate
//!
//! ## Contract
//!
//! - `Fn(<Pattern>, <Text>) -> bool`: whether the cached compiled expression
//!   finds a match anywhere in `<Text>`; an invalid or oversized pattern
//!   matches nothing.
//!
//! ## Limits
//!
//! - Unanchored: use `^...$` in the pattern for a whole-text match.

/// Whether `Pattern` matches anywhere in `Text`; invalid patterns do not match.
pub fn Fn(Pattern: &str, Text: &str) -> bool {
	match super::Cache::Fn(Pattern) {
		Ok(Compiled) => Compiled.is_match(Text),

		Err(_) => false,
	}
}
