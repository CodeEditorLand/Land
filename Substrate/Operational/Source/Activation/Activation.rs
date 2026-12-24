//! # Operational::Activation::Activation: one activation
//!
//! ## Contract
//!
//! - `Struct` MUST carry a cue, its guard, its state and its reason.
//!
//! ## Limits
//!
//! - A plain value; its constructors and operations live in child modules.

pub mod Check;

pub mod Digest;

pub mod Is_Active;

pub mod New;

pub mod New_With;

pub mod Parse;

pub mod Text;

pub mod Transition;

/// One activation: a cue, its guard, its state and its reason.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Struct {
	/// The cue that selected the cell.
	pub Cue:super::Cue::Struct,

	/// The guard that allowed or blocked it.
	pub Guard:super::Guard::Struct,

	/// The current state.
	pub State:super::State::Enum,

	/// Why the activation is in this state.
	pub Reason:super::Reason::Enum,
}
