//! # Hosted::Markdown::Table::Format::Text::Find: find a pattern from an offset
//!
//! ## Contract
//!
//! - `Fn(<Text>, <From>, <Pattern>) -> Option<usize>`: the first position of
//!   `Pattern` at or after `From`.
//!
//! ## Limits
//!
//! - Byte offsets only; no boundary checks.

/// The first position of `Pattern` at or after `From`.
pub(in crate::Markdown::Table::Format) fn Fn(
	Text: &str,

	From: usize,

	Pattern: &str,
) -> Option<usize> {
	Text[From..].find(Pattern).map(|At| From + At)
}
