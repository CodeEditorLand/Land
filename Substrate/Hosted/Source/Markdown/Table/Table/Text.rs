//! # Hosted::Markdown::Table::Table::Text: render the table
//!
//! ## Contract
//!
//! - `Struct::Text() -> String`: renders the table, every line terminated by a
//!   newline.
//!
//! ## Limits
//!
//! - Does not normalise column widths; `Markdown::Table::Format::Fn` does.

impl TableTableRow {

	/// Renders the table, every line terminated by a newline.
	pub fn Text(&self) -> String { format!("{}\n", self.Lines.join("\n")) }
}

use super::TableTableRow;
