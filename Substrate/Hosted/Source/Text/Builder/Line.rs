//! # Hosted::Text::Builder::Line: append a line
//!
//! ## Contract
//!
//! - `Struct::Line(<Value>) -> &mut Struct`: appends one text fragment followed
//!   by a newline to the buffer in place.
//!
//! ## Limits
//!
//! - Appends one newline; no wrapping or trimming.

impl TextBuilderRow {

	/// Appends one text fragment followed by a newline.
	pub fn Line(&mut self, Value:&str) -> &mut Self {
		self.Buffer.push_str(Value);

		self.Buffer.push('\n');

		self
	}
}

use super::TextBuilderRow;
