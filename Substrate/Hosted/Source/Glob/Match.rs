//! # Hosted::Glob::Match: cached linear-time `*` / `?` wildcard matching
//!
//! ## Contract
//!
//! - `Fn(<Pattern>, <Text>) -> bool`: whole-text match with `*` (any run) and
//!   `?` (one character); all other characters (including `\`) are literal.
//! - `MUST` never panic: empty pattern matches only empty text, `*` matches the
//!   empty text, and a trailing run of `*` is accepted.
//! - `MUST` match through the bounded `Cache` of compiled `Compile::Pattern`
//!   tables: no recursion and no exponential or quadratic backtracking.
//!
//! ## Limits
//!
//! - No escapes (use `Match_Escaped`), character classes or brace alternation.

/// Whether `Text` matches `Pattern`, where `*` is any run and `?` one char.
pub fn Fn(Pattern: &str, Text: &str) -> bool {
	super::Cache::Fn(Pattern, false).Matches(Text)
}
