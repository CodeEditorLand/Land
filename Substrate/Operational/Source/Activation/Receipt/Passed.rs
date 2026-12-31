//! # Operational::Activation::Receipt::Passed: whether the invocation passed
//!
//! ## Contract
//!
//! - `Passed(&self) -> bool` MUST report whether the invocation succeeded.
//!
//! ## Limits
//!
//! - Only `Completed` passes.

impl super::ActivationReceipt {
	/// Whether the invocation succeeded.
	pub fn Passed(&self) -> bool {
		self.Outcome == super::super::Outcome::ActivationOutcomeEnum::Completed
	}
}
