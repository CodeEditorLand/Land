//! # Hosted::Markdown::Table::Table::Align: add the alignment separator row
//!
//! ## Contract
//!
//! - `Struct::Align(<Aligns>) -> Struct`: adds the alignment separator row.
//!
//! ## Limits
//!
//! - Uses the align cells as given; no validation.

impl TableTableRow {
	/// Adds the alignment separator row.
	pub fn Align(mut self, Aligns: &[&str]) -> Self {
		self.Lines.push(format!("|{}|", Aligns.join("|")));

		self
	}
}

use super::TableTableRow;
