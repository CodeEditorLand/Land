//! # Hosted::Markdown::Table::Format::Text::Emit: write the em quad as its entity
//!
//! ## Contract
//!
//! - `Fn(<Text>) -> String`: the text with the em quad written as the entity
//!   the source carries.
//!
//! ## Limits
//!
//! - Replaces the em quad only.

/// The text with the em quad written as the entity the source carries.
pub(in crate::Markdown::Table::Format) fn Fn(Text: &str) -> String {
	Text.replace(super::Quad::Const, super::Entity::Const)
}
