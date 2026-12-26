//! # Hosted::Text::Builder::Text: append a text fragment
//!
//! ## Contract
//!
//! - `Struct::Text(<Value>) -> &mut Struct`: appends one text fragment.
//!
//! ## Limits
//!
//! - Appends verbatim; no newline is added.

impl Struct {

	/// Appends one text fragment.
	pub fn Text(&mut self, Value:&str) -> &mut Self {
		self.Parts.push(Value.to_string());

		self
	}
}

use super::Struct;
