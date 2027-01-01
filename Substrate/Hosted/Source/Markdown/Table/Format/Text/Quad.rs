//! # Hosted::Markdown::Table::Format::Text::Quad: the em quad spacer
//!
//! ## Contract
//!
//! - `Const`: the em quad a table uses as a spacer, and the entity it is
//!   written as.
//!
//! ## Limits
//!
//! - A single character constant.

/// The em quad a table uses as a spacer, and the entity it is written as.
pub(in crate::Markdown::Table::Format) const Const: &str = "\u{2001}";
