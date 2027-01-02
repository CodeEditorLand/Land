//! # Operational::Activation::Machine::Name: the machine's lowercase name
//!
//! ## Contract
//!
//! - `Fn(&ActivationMachine) -> &'static str` MUST return the declared
//!   lowercase name.
//!
//! ## Limits
//!
//! - Derived from `ActivationMachine::As_Str`.

/// The variant's declared literal.
pub fn Fn(Machine: &super::ActivationMachine) -> &'static str {
	(*Machine).As_Str()
}
