//! # Hosted::Regex: bounded regular-expression compilation and matching
//!
//! ## Contract
//!
//! - `Compile::Fn(<Pattern>) -> Result<Regex, String>`: builds one Rust
//!   `regex::Regex` with explicit bounded compilation limits (4 MiB compiled
//!   program, 4 MiB DFA, nesting depth 128); an invalid or oversized pattern is
//!   refused with the compiler's message, never a panic.
//! - `Compile::With_Options::Fn(<Pattern>,
//!   &Compile::Options::CompileOptionsRow)` applies the same bounds with
//!   `Case_Insensitive`, `Multi_Line` and `Dot_Matches_New_Line` flags for
//!   JavaScript-style `i`/`m`/`s` callers.
//! - `Cache::Fn(<Pattern>) -> Result<Arc<Regex>, String>`: process-wide bounded
//!   (least-recently-used, `Cache::Capacity = 256`) cache of compiled patterns;
//!   `Cache::Len::Fn()` and `Cache::Clear::Fn()` inspect and reset it. Errors
//!   are returned but not cached.
//! - `Is_Match::Fn(<Pattern>, <Text>) -> bool`: cached `is_match`; an invalid
//!   pattern matches nothing.
//! - `Find::Fn(<Pattern>, <Text>) -> Option<String>`: cached first match text.
//! - `Replace_All::Fn(<Pattern>, <Text>, <Replacement>) -> String`: cached
//!   replacement (`$1`/`${name}` capture syntax); an invalid pattern returns
//!   the input unchanged.
//! - `Escape::Fn(<Text>) -> String`: quotes every Rust-regex metacharacter so
//!   the result matches `<Text>` literally; `Escape_JavaScript::Fn` quotes the
//!   JavaScript regex-literal body (including `/`) for Syntactic emission.
//! - `MUST` never backtrack exponentially: Rust `regex` is linear-time; this
//!   module adds no look-around or backreference grammar.
//!
//! ## Limits
//!
//! - Rust `regex` syntax only: no look-around, backreferences or recursion.
//! - The cache is bounded by entry count, not total pattern bytes; callers
//!   matching very large generated patterns should call `Compile::Fn` once.
//! - `Is_Match`, `Find` and `Replace_All` swallow a compile error as the
//!   documented fallback; callers that must report the error use `Compile::Fn`
//!   or `Cache::Fn` directly.

pub mod Cache;

pub mod Compile;

pub mod Escape;

pub mod Escape_JavaScript;

pub mod Find;

pub mod Is_Match;

pub mod Replace_All;
