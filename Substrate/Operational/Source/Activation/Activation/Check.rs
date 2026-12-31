//! # Operational::Activation::Activation::Check: validate an activation
//!
//! ## Contract
//!
//! - `Check(&self) -> Result<(), String>` MUST check that the activation names
//!   its cue and guard and that state and reason agree.
//!
//! ## Limits
//!
//! - Refuses idle+allowed and ready+blocked combinations.

impl super::ActivationActivation {
	/// Check that the activation names its cue and guard.
	pub fn Check(&self) -> Result<(), String> {
		self.Cue.Check()?;

		self.Guard.Check()?;

		if self.State == super::super::State::ActivationStateEnum::Idle
			&& self.Reason == super::super::Reason::ActivationReason::Allowed
		{
			return Err(format!(
				"activation `{}` is idle but claims to be allowed",
				self.Cue.Name
			));
		}

		if self.State == super::super::State::ActivationStateEnum::Ready
			&& self.Reason == super::super::Reason::ActivationReason::Blocked
		{
			return Err(format!(
				"activation `{}` is ready but claims to be blocked",
				self.Cue.Name
			));
		}

		Ok(())
	}
}
