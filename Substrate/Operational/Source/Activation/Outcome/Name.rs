//! # Operational::Activation::Outcome::Name: the outcome's lowercase name
//!
//! ## Contract
//!
//! - `Name(&self) -> &'static str` MUST return the lowercase name.
//!
//! ## Limits
//!
//! - One literal per variant.

impl super::ActivationOutcomeEnum {
	/// The outcome's lowercase name.
	pub fn Name(&self) -> &'static str {
		match self {
			Self::Completed => "completed",

			Self::Refused => "refused",

			Self::Failed => "failed",
		}
	}
}
