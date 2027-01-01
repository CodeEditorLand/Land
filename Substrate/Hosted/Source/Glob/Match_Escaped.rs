//! # Hosted::Glob::Match_Escaped: cached linear-time `*` / `?` matching with escapes
//!
//! ## Contract
//!
//! - `Fn(<Pattern>, <Text>) -> bool`: whole-text match where `*` matches any
//!   run of zero or more characters, `?` matches exactly one character, and `\`
//!   followed by another character matches that character literally (`\*`,
//!   `\?`, `\\`). A trailing `\` is a literal backslash.
//! - `MUST` never panic: an empty pattern matches only empty text, `*` matches
//!   the empty text, and a trailing run of `*` is accepted.
//! - `MUST` compare Unicode scalar values, not bytes, match case-sensitively
//!   and run through the bounded `Cache` of compiled `Compile::Pattern` tables
//!   without recursive or exponential backtracking.
//!
//! ## Limits
//!
//! - No character classes, brace alternation or path-segment semantics; use
//!   `super::Match_Segments` for `/`-separated `**` patterns and `globset`
//!   callers for full shell syntax.

/// Whether `Text` matches `Pattern`, with `*`, `?` and `\` escapes.
pub fn Fn(Pattern: &str, Text: &str) -> bool {
	super::Cache::Fn(Pattern, true).Matches(Text)
}
