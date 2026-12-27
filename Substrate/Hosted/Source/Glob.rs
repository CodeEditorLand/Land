//! # Hosted::Glob: the shared `*` / `?` wildcard matcher
//!
//! ## Contract
//!
//! - `Match::Fn(<Pattern>, <Text>) -> bool`: matches the whole text against a
//!   pattern where `*` matches any run of zero or more characters and `?`
//!   matches exactly one character; every other character matches literally.
//! - `MUST` be iterative and total: no recursion, no panic, and no special
//!   meaning for path separators or dot files.
//! - `MUST` compare Unicode scalar values, not bytes.
//!
//! ## Limits
//!
//! - Only `*` and `?`: character classes (`[a-z]`), brace alternation, escaping
//!   and path-segment semantics belong to `globset` callers such as
//!   `Maintain`'s compiled file matcher.
//! - Worst case is quadratic in pattern and text length; intended for short
//!   host names, language globs and similar filter tokens, not whole-file
//!   matching.

pub mod Match;
