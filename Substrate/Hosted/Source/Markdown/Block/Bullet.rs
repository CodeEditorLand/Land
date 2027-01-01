//! # Hosted::Markdown::Block::Bullet: a bullet list
//!
//! ## Contract
//!
//! - `Fn(<Items>) -> String`: one `- ` item per entry, trimmed, joined by
//!   newlines.
//! - `MUST` trim each item (mechanism: `Item.trim()`).
//!
//! ## Limits
//!
//! - Does not escape inline Markdown in the items.
//! - Empty input yields an empty string.

/// Renders a bullet list with one `- ` item per entry.
pub fn Fn(Items: &[&str]) -> String {
	Items
		.iter()
		.map(|Item| format!("- {}", Item.trim()))
		.collect::<Vec<_>>()
		.join("\n")
}
