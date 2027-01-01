//! # Hosted::Regex::Compile: one bounded regular expression
//!
//! ## Contract
//!
//! - `Fn(<Pattern>) -> Result<regex::Regex, String>`: builds one Rust `regex`
//!   with explicit compilation bounds: 4 MiB compiled program, 4 MiB DFA cache
//!   and 128 levels of nesting. An invalid or oversized pattern is refused with
//!   the compiler's message, never a panic.
//! - `Options::CompileOptionsRow` + `With_Options::Fn` apply the same bounds
//!   with `Case_Insensitive`, `Multi_Line` and `Dot_Matches_New_Line` flags for
//!   callers that translate JavaScript `i`/`m`/`s` options.
//!
//! ## Limits
//!
//! - Bounds are deliberately generous for host globs and when-clause patterns
//!   but reject pathological generated expressions instead of stalling.

pub mod Options;

pub mod With_Options;

/// Compiled-program byte limit for one pattern.
pub const Size_Limit: usize = 4 * 1024 * 1024;

/// DFA cache byte limit for one pattern.
pub const DFA_Size_Limit: usize = 4 * 1024 * 1024;

/// Maximum nesting depth for groups and repetitions.
pub const Nest_Limit: u32 = 128;

/// Compiles one bounded regular expression.
pub fn Fn(Pattern: &str) -> Result<regex::Regex, String> {
	regex::RegexBuilder::new(Pattern)
		.size_limit(Size_Limit)
		.dfa_size_limit(DFA_Size_Limit)
		.nest_limit(Nest_Limit)
		.build()
		.map_err(|Error| Error.to_string())
}
