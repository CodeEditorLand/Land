//! # Hosted::Markdown::Table::Format::Pipe::Reflow: lines one pipe table renders as
//!
//! ## Contract
//!
//! - `Fn(<Rows>, <Marker>) -> Vec<String>`: the lines one pipe table renders
//!   as, each column at least three wide.
//!
//! ## Limits
//!
//! - Delegates row and ruler rendering to `Pad::Fn` and `Ruler::Fn`.

/// The lines one pipe table renders as.
pub(in crate::Markdown::Table::Format) fn Fn(
	Rows: &[Vec<String>],

	Marker: &[crate::Markdown::Table::Align::TableAlign],
) -> Vec<String> {
	let mut Widths: Vec<usize> = vec![3; Marker.len()];

	for Row in Rows {
		for (Index, Cell) in Row.iter().enumerate() {
			let Wide = Cell.chars().count();

			if Wide > Widths[Index] {
				Widths[Index] = Wide;
			}
		}
	}

	let mut Lines: Vec<String> = Vec::new();

	Lines.push(super::Pad::Fn(&Rows[0], &Widths));

	Lines.push(super::Ruler::Fn(Marker, &Widths));

	for Row in Rows.iter().skip(1) {
		Lines.push(super::Pad::Fn(Row, &Widths));
	}

	Lines
}
