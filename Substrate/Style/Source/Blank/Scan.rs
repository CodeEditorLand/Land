//! # Style::Blank::Scan: what one line did to the depths
//!
//! ## Contract
//!
//! - `BlankScan` records what one line did: `Paren` and `Brace` deltas, the
//!   last code character `Last`, and whether it ends inside a `Block` comment
//!   or a `String`.
//!
//! ## Limits
//!
//! - A plain value; the dialect scanner fills it.

/// What one line did to the depths.
#[derive(Debug, Clone, Default)]
pub struct BlankScan {
	/// How many parentheses the line opened, less how many it closed.
	pub Paren: i64,

	/// How many braces the line opened, less how many it closed.
	pub Brace: i64,

	/// The last code character on the line, or none for a blank line.
	pub Last: Option<char>,

	/// Whether the line ends inside a `/* */` comment.
	pub Block: bool,

	/// Whether the line ends inside a string, a character or a raw string.
	pub String: bool,
}
