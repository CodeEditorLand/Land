//! # Projective::Render::Text::Cell_Text: the text of one cell row
//!
//! ## Contract
//!
//! - `Fn(&Cell::Struct) -> &str` MUST return the cell's text.
//!
//! ## Limits
//!
//! - Borrows the cell text.

/// The text of one cell before rendering.
pub(in crate::Render) fn Fn(Cell:&super::super::Cell::Struct) -> &str {

	&Cell.Body.Text
}
