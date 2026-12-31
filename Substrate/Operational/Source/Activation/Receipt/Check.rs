//! # Operational::Activation::Receipt::Check: validate a receipt
//!
//! ## Contract
//!
//! - `Check(&self) -> Result<(), String>` MUST check that the receipt names its
//!   evidence and a valid attempt.
//!
//! ## Limits
//!
//! - Refuses empty or multi-line evidence.

impl super::ActivationReceipt {
	/// Check that the receipt names its evidence and a valid attempt.
	pub fn Check(&self) -> Result<(), String> {
		self.Invocation.Check()?;

		if self.Evidence.is_empty() {
			return Err(format!(
				"receipt for `{}` has no evidence",
				self.Invocation.Activation.Cue.Name
			));
		}

		if !Evidential::Field::Single_Line::Fn(&self.Evidence) {
			return Err(format!(
				"receipt for `{}` has evidence with a tab, newline or \
				 carriage return",
				self.Invocation.Activation.Cue.Name
			));
		}

		Ok(())
	}
}
