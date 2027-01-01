//! # Operational::Activation::Machine::Parse: parse a machine name
//!
//! ## Contract
//!
//! - `Fn(<Name>) -> Option<ActivationMachine>` MUST parse the declared
//!   lowercase name.
//!
//! ## Limits
//!
//! - An unknown name yields `None`.

/// Parse the variant from its declared literal.
pub fn Fn(Name:&str) -> Option<super::ActivationMachine> {

	match Name {
		"build" => Some(super::ActivationMachine::Build),

		"runtime" => Some(super::ActivationMachine::Runtime),

		"dev" => Some(super::ActivationMachine::Dev),

		"recovery" => Some(super::ActivationMachine::Recovery),

		_ => None,
	}
}
