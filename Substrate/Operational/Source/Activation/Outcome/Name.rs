//! # Operational::Activation::Outcome::Name: the outcome's lowercase name
//!
//! ## Contract
//!
//! - `Fn(&ActivationOutcomeEnum) -> &'static str` MUST return the lowercase
//!   name.
//!
//! ## Limits
//!
//! - Derived from `ActivationOutcomeEnum::As_Str`.

/// The outcome's lowercase name.
pub fn Fn(Outcome: &super::ActivationOutcomeEnum) -> &'static str {
	(*Outcome).As_Str()
}
