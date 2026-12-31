//! # Operational::Activation::Outcome::Parse: parse an outcome name
//!
//! ## Contract
//!
//! - `Parse(<Name>) -> Option<Self>` MUST parse an outcome from its lowercase
//!   or Debug name.
//!
//! ## Limits
//!
//! - An unknown name yields `None`.

impl super::ActivationOutcomeEnum {
	/// Parse an outcome from its lowercase or Debug name.
	pub fn Parse(Name:&str) -> Option<Self> {
		match Name {
			"completed" | "Completed" => Some(Self::Completed),

			"refused" | "Refused" => Some(Self::Refused),

			"failed" | "Failed" => Some(Self::Failed),

			_ => None,
		}
	}
}
