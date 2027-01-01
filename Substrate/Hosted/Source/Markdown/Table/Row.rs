//! # Hosted::Markdown::Table::Row: one padded pipe-table row
//!
//! ## Contract
//!
//! - `Fn(<Cells>, <Widths>) -> String`: one pipe-table row, every cell padded
//!   to its column width.
//! - `MUST` not panic when fewer widths than cells are given (mechanism:
//!   `unwrap_or(0)`).
//!
//! ## Limits
//!
//! - Widths count characters (`chars().count()`), not display columns.
//! - Does not escape cell text.

/// Renders one pipe-table row with every cell padded to its width.
pub fn Fn(Cells: &[String], Widths: &[usize]) -> String {
	let mut Parts: Vec<String> = vec![String::from("|")];

	for (Index, Cell) in Cells.iter().enumerate() {
		let Width = Widths.get(Index).copied().unwrap_or(0);

		let Fill = Width.saturating_sub(Cell.chars().count());

		Parts.push(format!(" {Cell}{} |", " ".repeat(Fill)));
	}

	Parts.join("")
}
