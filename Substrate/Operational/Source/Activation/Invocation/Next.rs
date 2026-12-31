//! # Operational::Activation::Invocation::Next: the next attempt
//!
//! ## Contract
//!
//! - `Next(&self) -> Self` MUST return the next invocation attempt, saturating
//!   at the maximum attempt.
//!
//! ## Limits
//!
//! - Clones the activation.

impl super::ActivationInvocation {
	/// The next invocation attempt, saturating at the maximum attempt.
	pub fn Next(&self) -> Self {
		Self {
			Activation:self.Activation.clone(),

			Attempt:self.Attempt.saturating_add(1),
		}
	}
}
