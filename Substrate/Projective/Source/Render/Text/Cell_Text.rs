//! # Projective::Render::Text::Cell_Text: the text of one cell
//!
//! ## Contract
//!
//! - `Fn(&Cell::Enum) -> &str` MUST return the cell's text.
//!
//! ## Limits
//!
//! - Borrows the cell text.

/// The text of one cell before rendering.
pub(in crate::Render) fn Fn(Cell:&super::super::Cell::Enum) -> &str {

	match Cell {
		super::super::Cell::Enum::Auto(Text)

		| super::super::Cell::Enum::Code(Text) => Text,
	}
}
