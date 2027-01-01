//! # Hosted::Markdown::Block::Paragraph: trimmed paragraph text
//!
//! ## Contract
//!
//! - `Fn(<Text>) -> String`: returns `<Text>` with surrounding whitespace
//!   trimmed.
//! - `MUST` trim both ends (mechanism: `trim`).
//!
//! ## Limits
//!
//! - Does not wrap or escape the text.

/// Renders a paragraph with surrounding whitespace trimmed.
pub fn Fn(Text: &str) -> String { Text.trim().to_string() }
