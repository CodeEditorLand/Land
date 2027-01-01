//! # Hosted::Markdown::Table::Table::Row: add one body row
//!
//! ## Contract
//!
//! - `Struct::Row(<Cells>) -> Struct`: adds one body row.
//!
//! ## Limits
//!
//! - Joins cells with ` | `; no escaping or padding.

impl TableTableRow {
	/// Adds one body row.
	pub fn Row(mut self, Cells: &[String]) -> Self {
		self.Lines.push(format!("| {} |", Cells.join(" | ")));

		self
	}
}

use super::TableTableRow;
