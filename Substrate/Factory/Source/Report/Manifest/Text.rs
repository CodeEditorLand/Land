//! # Factory::Report::Manifest::Text: render every record
//!
//! ## Contract
//!
//! - `Struct::Text(&self) -> String`: renders every record, one per line.
//!
//! ## Limits
//!
//! - Each line is `Record::Text::Fn` plus a newline.

impl Struct {

	/// Render every record, one per line.
	pub fn Text(&self) -> String {
		let mut Out = String::new();

		for Record in &self.Entries {
			Out.push_str(&Record.Text());

			Out.push('\n');
		}

		Out
	}
}

use super::Struct;
