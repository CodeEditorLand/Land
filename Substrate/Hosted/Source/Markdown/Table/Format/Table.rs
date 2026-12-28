//! # Hosted::Markdown::Table::Format::Table: align pipe tables and render markup tables
//!
//! ## Contract
//!
//! - `Fn(<Text>) -> String`: the text with every pipe table aligned and every
//!   markup table rendered.
//!
//! ## Limits
//!
//! - Delegates to `Pipe::Pipes::Fn` then `Markup::Blocks::Fn`.

/// The text with every pipe table aligned and every markup table rendered.
pub(super) fn Fn(Text:&str) -> String {

	super::Markup::Blocks::Fn(&super::Pipe::Pipes::Fn(Text))
}
