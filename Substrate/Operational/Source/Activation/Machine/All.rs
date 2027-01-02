//! # Operational::Activation::Machine::All: every machine
//!
//! ## Contract
//!
//! - `Fn() -> [ActivationMachine; ActivationMachine::ALL.len()]` MUST return
//!   every machine.
//!
//! ## Limits
//!
//! - Four machines only.

/// Every machine.
pub fn Fn() -> [Machine; Machine::ALL.len()] {
	Machine::ALL.try_into().unwrap()
}

use super::ActivationMachine as Machine;
