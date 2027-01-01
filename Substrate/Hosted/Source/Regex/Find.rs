//! # Hosted::Regex::Find: cached first-match text
//!
//! ## Contract
//!
//! - `Fn(<Pattern>, <Text>) -> Option<String>`: the first matched substring, or
//!   `None` when there is no match or the pattern is invalid.
//!
//! ## Limits
//!
//! - Returns owned match text, not capture groups; use `Cache::Fn` directly
//!   when captures are needed.

/// Returns the first substring of `Text` matched by `Pattern`.
pub fn Fn(Pattern: &str, Text: &str) -> Option<String> {
	let Compiled = super::Cache::Fn(Pattern).ok()?;

	Compiled.find(Text).map(|Found| Found.as_str().to_string())
}
