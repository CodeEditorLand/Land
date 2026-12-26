//! # Factory::Report::Record::Check: check one record
//!
//! ## Contract
//!
//! - `Struct::Check(&self) -> Result<(), String>`: checks that the record names
//!   its shape and call site.
//!
//! ## Limits
//!
//! - Checks presence only; no format validation.

impl Struct {

	/// Check that the record names its shape and call site.
	pub fn Check(&self) -> Result<(), String> {
		if self.Shape.is_empty() {
			return Err(String::from("expansion record has no shape name"));
		}

		if self.Here.is_empty() {
			return Err(format!(
				"expansion record for `{}` has no call-site path",

				self.Shape
			));
		}

		Ok(())
	}
}

use super::Struct;
