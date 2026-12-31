//! # Operational::Activation::Outcome::All: every outcome
//!
//! ## Contract
//!
//! - `All() -> [Self; 3]` MUST return every outcome.
//!
//! ## Limits
//!
//! - Three outcomes only.

impl super::ActivationOutcomeEnum {
	/// Every outcome.
	pub fn All() -> [Self; 3] { [Self::Completed, Self::Refused, Self::Failed] }
}
