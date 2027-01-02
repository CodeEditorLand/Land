//! # Operational::Activation::Machine: the four activation machines
//!
//! ## Contract
//!
//! - `ActivationMachine` MUST be one of the four machines that may activate a
//!   cell: `Build`, `Runtime`, `Dev`, `Recovery`.
//!
//! ## Limits
//!
//! - Declared through `Carrier::Define_Closed_Enum!`; `Name`, `Parse` and `All`
//!   wrap the generated `ALL`/`As_Str`/`From_Str`.

#[path = "Machine/All.rs"]
pub mod All;

#[path = "Machine/Name.rs"]
pub mod Name;

#[path = "Machine/Parse.rs"]
pub mod Parse;

::Carrier::Define_Closed_Enum!(
	ActivationMachine,
	Labels = ["build", "runtime", "dev", "recovery"],
	Build,
	Runtime,
	Dev,
	Recovery
);
