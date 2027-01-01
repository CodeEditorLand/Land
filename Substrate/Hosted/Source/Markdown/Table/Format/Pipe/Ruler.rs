//! # Hosted::Markdown::Table::Format::Pipe::Ruler: rebuilt delimiter row
//!
//! ## Contract
//!
//! - `Fn(<Marker>, <Widths>) -> String`: the delimiter row, rebuilt at each
//!   column's width.
//!
//! ## Limits
//!
//! - Delegates to `Markdown::Table::Rule::Fn`.

/// The delimiter row, rebuilt at each column's width.
pub(in crate::Markdown::Table::Format) fn Fn(
	Marker: &[crate::Markdown::Table::Align::TableAlign],

	Widths: &[usize],
) -> String {
	crate::Markdown::Table::Rule::Fn(Marker, Widths)
}
