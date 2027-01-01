//! # Operational::Activation::Outcome::Name: the outcome's lowercase name
//!
//! ## Contract
//!
//! - `Fn(&ActivationOutcomeEnum) -> &'static str` MUST return the lowercase
//!   name.
//!
//! ## Limits
//!
//! - One literal per variant.

/// The outcome's lowercase name.
pub fn Fn(Outcome:&super::ActivationOutcomeEnum) -> &'static str {

	match Outcome {
		super::ActivationOutcomeEnum::Completed => "completed",

		super::ActivationOutcomeEnum::Refused => "refused",

		super::ActivationOutcomeEnum::Failed => "failed",
	}
}
