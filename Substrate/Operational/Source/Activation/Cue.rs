//! # Operational::Activation::Cue: a request to activate a cell
//!
//! ## Contract
//!
//! - `Struct` MUST carry the cue name and the machine that received it.
//!
//! ## Limits
//!
//! - A plain value; `New`, `Check`, `Text` and `Parse` live in child modules.

pub mod Check;

pub mod New;

pub mod Parse;

pub mod Text;

/// A request to activate a cell.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Struct {
	/// The cue name.
	pub Name:String,

	/// The machine that received it.
	pub Machine:super::Machine::Enum,
}
