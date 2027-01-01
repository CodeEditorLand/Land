//! # Hosted::Markdown::Block::Heading: a `#`-prefixed heading
//!
//! ## Contract
//!
//! - `Fn(<Level>, <Text>) -> String`: renders `#`-prefixed, clamping `<Level>`
//!   to `1..=6` and trimming `<Text>`.
//! - `MUST` clamp the level to `1..=6` (mechanism: `clamp(1, 6)`).
//!
//! ## Limits
//!
//! - Does not escape inline Markdown in the text.

/// Renders a `#`-prefixed heading, clamping the level to 1..=6.
pub fn Fn(Level: usize, Text: &str) -> String {
	format!("{} {}", "#".repeat(Level.clamp(1, 6)), Text.trim())
}
