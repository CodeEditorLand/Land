//! # Operational::Activation::Cue::Check: validate a cue
//!
//! ## Contract
//!
//! - `Check(&self) -> Result<(), String>` MUST check that the cue is named
//!   without key delimiters.
//!
//! ## Limits
//!
//! - Refuses an empty name, a colon, or a tab/newline/carriage return.

impl super::ActivationCue {
	/// Check that the cue is named without key delimiters.
	pub fn Check(&self) -> Result<(), String> {
		if self.Name.is_empty() {
			return Err(String::from("activation cue has no name"));
		}

		if self.Name.contains(':')
			|| !Evidential::Field::Single_Line::Fn(&self.Name)
		{
			return Err(String::from(
				"activation cue name contains a colon, tab, newline or \
				 carriage return",
			));
		}

		Ok(())
	}
}
