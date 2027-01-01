//! # Hosted::Text::Builder::Char: append one character
//!
//! ## Contract
//!
//! - `Struct::Char(<Value>) -> &mut Struct`: appends one character to the
//!   buffer in place.
//!
//! ## Limits
//!
//! - Appends exactly one character.

impl TextBuilderRow {

	/// Appends one character.
	pub fn Char(&mut self, Value:char) -> &mut Self {
		self.Buffer.push(Value);

		self
	}
}

use super::TextBuilderRow;
