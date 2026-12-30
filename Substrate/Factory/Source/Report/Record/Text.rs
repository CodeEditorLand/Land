//! # Factory::Report::Record::Text: render one record
//!
//! ## Contract
//!
//! - `Struct::Text(&self) -> String`: renders the record as one tab-separated
//!   line.
//!
//! ## Limits
//!
//! - Delegates joining to `Evidential::Record::Join::Fn`.

impl Struct {

	/// Render the record as one tab-separated line.
	pub fn Text(&self) -> String {
		let ID = self.ID.to_string();

		Evidential::Record::Join::Fn(
			self.Word.Name(),

			&[
				&self.Shape,

				&ID,

				&self.Here,

				&self.There,

				&self.Origin,

				&self.Input,

				&self.Output,
			],
		)
	}
}

use super::Struct;
