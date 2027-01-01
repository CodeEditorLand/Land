//! # Operational::Activation::Machine::Name: the machine's lowercase name
//!
//! ## Contract
//!
//! - `Fn(&ActivationMachine) -> &'static str` MUST return the declared
//!   lowercase name.
//!
//! ## Limits
//!
//! - One literal per variant.

/// The variant's declared literal.
pub fn Fn(Machine:&super::ActivationMachine) -> &'static str {

	match Machine {
		super::ActivationMachine::Build => "build",

		super::ActivationMachine::Runtime => "runtime",

		super::ActivationMachine::Dev => "dev",

		super::ActivationMachine::Recovery => "recovery",
	}
}
