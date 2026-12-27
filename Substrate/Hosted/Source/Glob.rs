//! # Hosted::Glob: the shared wildcard matchers
//!
//! ## Contract
//!
//! - `Match::Fn(<Pattern>, <Text>) -> bool`: matches the whole text against a
//!   pattern where `*` matches any run of zero or more characters and `?`
//!   matches exactly one character; every other character matches literally.
//! - `Match_Escaped::Fn(<Pattern>, <Text>) -> bool`: the same whole-text match
//!   with `\` escapes (`\*`, `\?`, `\\` and any other escaped character match
//!   literally; a trailing `\` is a literal backslash).
//! - `Match_Segments::Fn(<Pattern>, <Entry>) -> bool`: matches `/`-split
//!   segment slices where a `**` segment spans zero or more entry segments and
//!   every other segment goes through `Match_Escaped::Fn`.
//! - `MUST` be iterative and total: no recursion, no panic, and no special
//!   meaning for path separators or dot files in `Match`/`Match_Escaped`.
//! - `MUST` compare Unicode scalar values, not bytes.
//! - `MUST` match case-sensitively.
//!
//! ## Limits
//!
//! - No character classes (`[a-z]`) or brace alternation: those belong to
//!   `globset` callers such as `Maintain`'s compiled file matcher.
//! - `Match_Segments` recognises `**` only as a whole unescaped segment and
//!   does not split or normalise paths itself.
//! - Worst case is quadratic in pattern and text length; intended for short
//!   host names, language globs and similar filter tokens, not whole-file
//!   matching.

pub mod Match;

pub mod Match_Escaped;

pub mod Match_Segments;
