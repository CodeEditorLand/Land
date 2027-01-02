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
	super::ActivationOutcomeEnum::From_Str(Name).or_else(|| {
		super::ActivationOutcomeEnum::ALL
			.iter()
			.copied()
			.find(|Each| format!("{:?}", Each) == Name)
	})
}
