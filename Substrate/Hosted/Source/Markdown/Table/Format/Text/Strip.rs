//! # Hosted::Markdown::Table::Format::Text::Strip: trim ASCII whitespace
//!
//! ## Contract
//!
//! - `Fn(<Text>) -> String`: the text without the whitespace around it, keeping
//!   the em quad.
//!
//! ## Limits
//!
//! - ASCII whitespace only.

/// The text without the whitespace around it, keeping the em quad.
pub(in crate::Markdown::Table::Format) fn Fn(Text: &str) -> String {
	Text.trim_matches(|Each: char| Each.is_ascii_whitespace()).to_string()
}
