//! # Hosted::Text::Builder::Line: append a line
//!
//! ## Contract
//!
//! - `Struct::Line(<Value>) -> &mut Struct`: appends one text fragment followed
//!   by a newline.
//!
//! ## Limits
//!
//! - Appends one newline; no wrapping or trimming.

impl Struct {

	/// Appends one text fragment followed by a newline.
	pub fn Line(&mut self, Value:&str) -> &mut Self {
		self.Parts.push(format!("{Value}\n"));

		self
	}
}

use super::Struct;
