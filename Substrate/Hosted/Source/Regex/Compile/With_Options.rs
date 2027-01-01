//! # Hosted::Regex::Compile::With_Options: one bounded regular expression with flags
//!
//! ## Contract
//!
//! - `Fn(<Pattern>, &Options) -> Result<regex::Regex, String>`: the same
//!   bounded compilation as `Compile::Fn` (4 MiB compiled program, 4 MiB DFA
//!   cache, 128 levels of nesting) with the caller's `Case_Insensitive`,
//!   `Multi_Line` and `Dot_Matches_New_Line` flags applied. An invalid or
//!   oversized pattern is refused with the compiler's message, never a panic.
//! - `Options::Default` keeps `Compile::Fn`'s behaviour exactly.
//!
//! ## Limits
//!
//! - Bounds are deliberately generous for host globs and when-clause patterns
//!   but reject pathological generated expressions instead of stalling.

use super::{DFA_Size_Limit, Nest_Limit, Options, Size_Limit};

/// Compiles one bounded regular expression with the given flags.
pub fn Fn(
	Pattern: &str,

	Options: &Options::CompileOptionsRow,
) -> Result<regex::Regex, String> {
	regex::RegexBuilder::new(Pattern)
		.case_insensitive(Options.Case_Insensitive)
		.multi_line(Options.Multi_Line)
		.dot_matches_new_line(Options.Dot_Matches_New_Line)
		.size_limit(Size_Limit)
		.dfa_size_limit(DFA_Size_Limit)
		.nest_limit(Nest_Limit)
		.build()
		.map_err(|Error| Error.to_string())
}
