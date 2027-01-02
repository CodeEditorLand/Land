//! # Operational::Activation::Outcome::All: every outcome
//!
//! ## Contract
//!
//! - `Fn() -> [ActivationOutcomeEnum; ActivationOutcomeEnum::ALL.len()]` MUST
//!   return every outcome.
//!
//! ## Limits
//!
//! - Three outcomes only.

/// Every outcome.
pub fn Fn() -> [Outcome; Outcome::ALL.len()] {
	Outcome::ALL.try_into().unwrap()
}

use super::ActivationOutcomeEnum as Outcome;
