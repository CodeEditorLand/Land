//! # Hosted::Regex::Compile::Options: flags for one bounded regular expression
//!
//! ## Contract
//!
//! - `CompileOptionsRow`: `Case_Insensitive` (`(?i)`), `Multi_Line` (`(?m)`)
//!   and `Dot_Matches_New_Line` (`(?s)`) map to the same three flags JavaScript
//!   regular expressions expose as `i`, `m` and `s`; `Default` is all off.
//! - The struct is plain data: callers fill it from their own flag spelling
//!   (for example VS Code problem-matcher or snippet options) and pass it to
//!   `Compile::With_Options::Fn`.
//!
//! ## Limits
//!
//! - Only the three flags Rust's `regex` builder supports are modelled;
//!   JavaScript-only flags (`g`, `u`, `y`) stay with the caller.

/// Optional flags applied when compiling one bounded regular expression.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CompileOptionsRow {
	/// Match ASCII letters case-insensitively (`i`).
	pub Case_Insensitive: bool,

	/// Treat `^` and `$` as line anchors (`m`).
	pub Multi_Line: bool,

	/// Let `.` match `\n` (`s`).
	pub Dot_Matches_New_Line: bool,
}

impl CompileOptionsRow {
	/// Builds a flag set from the three boolean options.
	pub fn New(
		Case_Insensitive: bool,

		Multi_Line: bool,

		Dot_Matches_New_Line: bool,
	) -> Self {
		Self { Case_Insensitive, Multi_Line, Dot_Matches_New_Line }
	}
}
