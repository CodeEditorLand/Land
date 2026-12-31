//! # Operational::Activation::Guard::Check: validate a guard
//!
//! ## Contract
//!
//! - `Check(&self) -> Result<(), String>` MUST check that the guard is named
//!   without key delimiters.
//!
//! ## Limits
//!
//! - Refuses an empty name, a colon, or a tab/newline/carriage return.

impl super::ActivationGuard {
	/// Check that the guard is named without key delimiters.
	pub fn Check(&self) -> Result<(), String> {
		if self.Name.is_empty() {
			return Err(String::from("activation guard has no name"));
		}

		if self.Name.contains(':')
			|| !Evidential::Field::Single_Line::Fn(&self.Name)
		{
			return Err(String::from(
				"activation guard name contains a colon, tab, newline or \
				 carriage return",
			));
		}

		Ok(())
	}
}
