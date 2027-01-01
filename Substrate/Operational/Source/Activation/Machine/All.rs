//! # Operational::Activation::Machine::All: every machine
//!
//! ## Contract
//!
//! - `Fn() -> [ActivationMachine; 4]` MUST return every machine.
//!
//! ## Limits
//!
//! - Four machines only.

/// Every machine.
pub fn Fn() -> [super::ActivationMachine; 4] {

	[
		super::ActivationMachine::Build,

		super::ActivationMachine::Runtime,

		super::ActivationMachine::Dev,

		super::ActivationMachine::Recovery,
	]
}
