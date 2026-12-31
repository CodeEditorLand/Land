//! # Operational::Activation::Cue: a request to activate a cell
//!
//! ## Contract
//!
//! - `Struct` MUST carry the cue name and the machine that received it.
//!
//! ## Limits
//!
//! - A plain value; `New`, `Check`, `Text` and `Parse` live in child modules.

#[path = "Cue/Check.rs"]
pub mod Check;

#[path = "Cue/New.rs"]
pub mod New;

#[path = "Cue/Parse.rs"]
pub mod Parse;

#[path = "Cue/Text.rs"]
pub mod Text;

/// A request to activate a cell.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActivationCue {
	/// The cue name.
	pub Name:String,

	/// The machine that received it.
	pub Machine:super::Machine::ActivationMachine,
}
