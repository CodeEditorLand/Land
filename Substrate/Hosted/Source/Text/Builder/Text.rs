//! # Hosted::Text::Builder::Text: append a text fragment
//!
//! ## Contract
//!
//! - `Struct::Text(<Value>) -> &mut Struct`: appends one text fragment to the
//!   buffer in place.
//!
//! ## Limits
//!
//! - Appends verbatim; no newline is added.

impl TextBuilderRow {

	/// Appends one text fragment.
	pub fn Text(&mut self, Value:&str) -> &mut Self {
		self.Buffer.push_str(Value);

		self
	}
}

use super::TextBuilderRow;
