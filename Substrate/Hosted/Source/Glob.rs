//! # Hosted::Glob: the shared wildcard matchers
//!
//! ## Contract
//!
//! - `Compile::Fn(<Pattern>, <Escaped>) -> Pattern`: compiles a wildcard
//!   pattern once into a linear-time dynamic-programming matcher;
//!   `Pattern::Matches(<Text>) -> bool` matches the whole text.
//! - `Cache::Fn(<Pattern>, <Escaped>) -> Arc<Pattern>`: process-wide bounded
//!   (least-recently-used, `Cache::Capacity = 256`) cache of compiled
//!   patterns; `Cache::Len::Fn()` and `Cache::Clear::Fn()` inspect and reset
//!   it.
//! - `Match::Fn(<Pattern>, <Text>) -> bool`: matches the whole text against a
//!   pattern where `*` matches any run of zero or more characters and `?`
//!   matches exactly one character; every other character is literal.
//! - `Match_Escaped::Fn(<Pattern>, <Text>) -> bool`: the same whole-text match
//!   with `\` escapes (`\*`, `\?`, `\\` and any other escaped character match
//!   literally; a trailing `\` is a literal backslash).
//! - `Match_Segments::Fn(<Pattern>, <Entry>) -> bool`: matches `/`-split
//!   segment slices where a `**` segment spans zero or more entry segments and
//!   every other segment goes through `Match_Escaped::Fn`.
//! - `Escape::Fn(<Text>) -> String`: quotes `\`, `*` and `?` so literal text
//!   can be embedded in an escaped pattern.
//! - `MUST` be iterative and total: no recursion, no panic, and no special
//!   meaning for path separators or dot files in `Match`/`Match_Escaped`.
//! - `MUST` compare Unicode scalar values, not bytes, and match
//!   case-sensitively.
//! - `MUST` be backtracking-safe: compiled matching is `O(pattern * text)` with
//!   no exponential path.
//!
//! ## Limits
//!
//! - No character classes (`[a-z]`) or brace alternation: those belong to
//!   `globset` callers such as `Maintain`'s compiled file matcher.
//! - `Match_Segments` recognises `**` only as a whole unescaped segment and
//!   does not split or normalise paths itself.
//! - The shared cache is bounded by entry count (256); a caller matching an
//!   unbounded stream of distinct huge patterns should compile once and reuse
//!   `Compile::Pattern::Matches`.

pub mod Cache;

pub mod Compile;

pub mod Escape;

pub mod Match;

pub mod Match_Escaped;

pub mod Match_Segments;
