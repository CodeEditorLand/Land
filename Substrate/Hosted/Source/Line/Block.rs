//! # Hosted::Line::Block: terminate a block of lines
//!
//! ## Contract
//!
//! - `Fn(<Lines>) -> String`: joins lines and terminates the block with one
//!   newline; empty input yields `""`.
//!
//! ## Limits
//!
//! - No trailing whitespace is trimmed and no line is wrapped.

/// Joins lines and terminates the block with one newline.
pub fn Fn(Lines:&[String]) -> String {

	if Lines.is_empty() {
		return String::new();
	}

	super::End::Fn(&super::Join::Fn(Lines))
}
