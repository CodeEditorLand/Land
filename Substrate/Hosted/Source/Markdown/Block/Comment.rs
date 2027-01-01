//! # Hosted::Markdown::Block::Comment: an HTML comment block
//!
//! ## Contract
//!
//! - `Fn(<Text>) -> String`: renders an HTML comment block.
//! - `MUST` trim the text inside the comment (mechanism: `Text.trim()`).
//!
//! ## Limits
//!
//! - Does not strip `-->` from the text; a caller must not pass one.

/// Renders an HTML comment block.
pub fn Fn(Text: &str) -> String { format!("<!-- {} -->", Text.trim()) }
