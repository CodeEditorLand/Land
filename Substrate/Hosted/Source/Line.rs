//! # Hosted::Line: line-oriented output composition
//!
//! ## Contract
//!
//! - `Join(<Lines>) -> String`: joins lines with one newline.
//! - `End(<Text>) -> String`: returns `<Text>` followed by one newline.
//! - `Block(<Lines>) -> String`: joins lines and terminates the block with one
//!   newline; empty input yields `""`.
//!
//! ## Limits
//!
//! - No trailing whitespace is trimmed and no line is wrapped.

/// Joins lines with one newline.
pub fn Join(Lines:&[String]) -> String { Lines.join("\n") }

/// Returns `Text` followed by one newline.
pub fn End(Text:&str) -> String { format!("{Text}\n") }

/// Joins lines and terminates the block with one newline.
pub fn Block(Lines:&[String]) -> String {

	if Lines.is_empty() {
		return String::new();
	}

	End(&Join(Lines))
}
