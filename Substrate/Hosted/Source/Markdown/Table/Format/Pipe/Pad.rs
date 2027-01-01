//! # Hosted::Markdown::Table::Format::Pipe::Pad: one padded pipe-table row
//!
//! ## Contract
//!
//! - `Fn(<Row>, <Widths>) -> String`: one row, every cell padded to its
//!   column's width.
//!
//! ## Limits
//!
//! - Delegates to `Markdown::Table::Row::Fn`.

/// One row, every cell padded to its column's width.
pub(in crate::Markdown::Table::Format) fn Fn(
	Row: &[String],

	Widths: &[usize],
) -> String {
	crate::Markdown::Table::Row::Fn(Row, Widths)
}
