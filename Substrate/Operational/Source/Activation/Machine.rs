//! # Operational::Activation::Machine: the four activation machines
//!
//! ## Contract
//!
//! - `ActivationMachine` MUST be one of the four machines that may activate a cell: `Build`,
//!   `Runtime`, `Dev`, `Recovery`.
//!
//! ## Limits
//!
//! - A plain closed enum; `Name`, `Parse` and `All` live in child modules.

#[path = "Machine/All.rs"]
pub mod All;

#[path = "Machine/Name.rs"]
pub mod Name;

#[path = "Machine/Parse.rs"]
pub mod Parse;

/// One of the four machines that may activate a cell.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ActivationMachine {

	/// The build/expansion machine.
	Build,

	/// The product runtime machine.
	Runtime,

	/// The development/telemetry machine.
	Dev,

	/// The durable recovery machine.
	Recovery,
}
