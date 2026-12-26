//! # Hosted::Text::Builder::Char: append one character
//!
//! ## Contract
//!
//! - `Struct::Char(<Value>) -> &mut Struct`: appends one character.
//!
//! ## Limits
//!
//! - Appends exactly one character.

impl Struct {

	/// Appends one character.
	pub fn Char(&mut self, Value:char) -> &mut Self {
		self.Parts.push(Value.to_string());

		self
	}
}

use super::Struct;
