//! # Operational::Activation::Outcome::Parse: parse an outcome name
//!
//! ## Contract
//!
//! - `Fn(<Name>) -> Option<ActivationOutcomeEnum>` MUST parse an outcome from
//!   its lowercase or Debug name.
//!
//! ## Limits
//!
//! - An unknown name yields `None`.

/// Parse an outcome from its lowercase or Debug name.
pub fn Fn(Name: &str) -> Option<super::ActivationOutcomeEnum> {
	match Name {
		"completed" | "Completed" => {
			Some(super::ActivationOutcomeEnum::Completed)
		},

		"refused" | "Refused" => Some(super::ActivationOutcomeEnum::Refused),

		"failed" | "Failed" => Some(super::ActivationOutcomeEnum::Failed),

		_ => None,
	}
}
