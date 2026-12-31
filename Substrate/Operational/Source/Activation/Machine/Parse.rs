//! # Operational::Activation::Machine::Parse: parse a machine name
//!
//! ## Contract
//!
//! - `Parse(<Name>) -> Option<Self>` MUST parse the declared lowercase name.
//!
//! ## Limits
//!
//! - An unknown name yields `None`.

impl super::ActivationMachine {
	/// Parse the variant from its declared literal.
	pub fn Parse(Name:&str) -> Option<Self> {
		match Name {
			"build" => Some(Self::Build),

			"runtime" => Some(Self::Runtime),

			"dev" => Some(Self::Dev),

			"recovery" => Some(Self::Recovery),

			_ => None,
		}
	}
}
