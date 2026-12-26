//! # Pulse::Record::Entry::Check: validate one entry
//!
//! ## Contract
//!
//! - `Check() -> Result<(), String>` MUST check that no field contains a tab,
//!   newline or carriage return.
//!
//! ## Limits
//!
//! - Reports the first offending field.

impl super::Struct {

	/// Check that no field contains a tab, newline or carriage return.
	pub fn Check(&self) -> Result<(), String> {
		for Each in &self.Field {
			if !Evidential::Field::Single_Line::Fn(Each) {
				return Err(format!(
					"development entry field `{Each}` contains a tab, newline \
					 or carriage return"
				));
			}
		}

		Ok(())
	}
}
