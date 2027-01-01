//! # Operational::Activation::Outcome::All: every outcome
//!
//! ## Contract
//!
//! - `Fn() -> [ActivationOutcomeEnum; 3]` MUST return every outcome.
//!
//! ## Limits
//!
//! - Three outcomes only.

/// Every outcome.
pub fn Fn() -> [super::ActivationOutcomeEnum; 3] {

	[
		super::ActivationOutcomeEnum::Completed,

		super::ActivationOutcomeEnum::Refused,

		super::ActivationOutcomeEnum::Failed,
	]
}
