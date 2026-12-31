//! # Operational::Activation::Invocation::Check: validate an invocation
//!
//! ## Contract
//!
//! - `Check(&self) -> Result<(), String>` MUST check that the invocation is for
//!   a valid activation and a real attempt.
//!
//! ## Limits
//!
//! - Refuses attempt zero.

impl super::ActivationInvocation {
	/// Check that the invocation is for a valid activation and a real attempt.
	pub fn Check(&self) -> Result<(), String> {
		self.Activation.Check()?;

		if self.Attempt == 0 {
			return Err(String::from(
				"invocation attempt must be at least one",
			));
		}

		Ok(())
	}
}
