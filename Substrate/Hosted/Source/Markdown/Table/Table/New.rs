//! # Hosted::Markdown::Table::Table::New: start a table
//!
//! ## Contract
//!
//! - `Struct::New(<Headers>) -> Struct`: starts a table with its header row.
//!
//! ## Limits
//!
//! - Does not add the alignment separator row; `Align::Fn` does.

impl TableTableRow {
	/// Starts a table with its header row.
	pub fn New(Headers: &[&str]) -> Self {
		Self { Lines: vec![format!("| {} |", Headers.join(" | "))] }
	}
}

use super::TableTableRow;
