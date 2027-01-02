//! # Operational::Activation::Machine::Parse: parse a machine name
//!
//! ## Contract
//!
//! - `Fn(<Name>) -> Option<ActivationMachine>` MUST parse the declared
//!   lowercase name.
//!
//! ## Limits
//!
//! - An unknown name yields `None`; derived from `ActivationMachine::From_Str`.

/// Parse the variant from its declared literal.
pub fn Fn(Name: &str) -> Option<super::ActivationMachine> {
	super::ActivationMachine::From_Str(Name)
}
