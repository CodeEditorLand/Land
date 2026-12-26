//! # Hosted::Text::Builder::Finish: accumulated text
//!
//! ## Contract
//!
//! - `Struct::Finish() -> String`: consumes the builder and returns the
//!   accumulated text.
//!
//! ## Limits
//!
//! - Concatenates the appended parts in order.

impl Struct {

	/// Consumes the builder and returns the accumulated text.
	pub fn Finish(self) -> String { self.Parts.join("") }
}

use super::Struct;
