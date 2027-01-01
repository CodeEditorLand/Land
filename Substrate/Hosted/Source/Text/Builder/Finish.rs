//! # Hosted::Text::Builder::Finish: accumulated text
//!
//! ## Contract
//!
//! - `Struct::Finish() -> String`: consumes the builder and returns the
//!   accumulated buffer without copying it again.
//!
//! ## Limits
//!
//! - Returns the single buffer; no second join copy is made.

impl TextBuilderRow {

	/// Consumes the builder and returns the accumulated text.
	pub fn Finish(self) -> String { self.Buffer }
}

use super::TextBuilderRow;
