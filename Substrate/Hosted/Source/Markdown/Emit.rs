//! # Hosted::Markdown::Emit: format one Markdown text and write it if changed
//!
//! ## Contract
//!
//! - `Fn(At:&Path, Text:&str) -> Result<bool, String>`: run `Format::Fn(Text)`
//!   and write the result through `Hosted::File::Write_Changed`; the answer is
//!   whether the bytes changed.
//! - `MUST` format before comparing, so the emitted file is already normalised
//!   and a second emit reports unchanged (mechanism: `Format::Fn`).
//!
//! ## Limits
//!
//! - Does not render Markdown or choose the path; the emitter owns both.
//! - Does not wrap prose; `Format::Fn` owns the rules and their limits.
//!
//! Because: a Markdown emitter calls one function to get `Emit -> Format ->
//! Write` in the right order, so generated Markdown matches the formatter by
//! construction.

use std::path::Path;

/// Format `Text` and write it to `At` when the bytes changed.
///
/// # Errors
///
/// Returns `Err` when the file cannot be written.
pub fn Fn(At:&Path, Text:&str) -> Result<bool, String> {
	let Formatted = super::Format::Fn(Text);

	crate::File::Write_Changed(At, &Formatted)
}
