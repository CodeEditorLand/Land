//! # Operational::Activation::Activation: one activation
//!
//! ## Contract
//!
//! - `Struct` MUST carry a cue, its guard, its state and its reason.
//!
//! ## Limits
//!
//! - A plain value; its constructors and operations live in child modules.

#[path = "Activation/Check.rs"]
pub mod Check;

#[path = "Activation/Digest.rs"]
pub mod Digest;

#[path = "Activation/Is_Active.rs"]
pub mod Is_Active;

#[path = "Activation/New.rs"]
pub mod New;

#[path = "Activation/New_With.rs"]
pub mod New_With;

#[path = "Activation/Parse.rs"]
pub mod Parse;

#[path = "Activation/Text.rs"]
pub mod Text;

#[path = "Activation/Transition.rs"]
pub mod Transition;

/// One activation: a cue, its guard, its state and its reason.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActivationActivation {
	/// The cue that selected the cell.
	pub Cue:super::Cue::ActivationCue,

	/// The guard that allowed or blocked it.
	pub Guard:super::Guard::ActivationGuard,

	/// The current state.
	pub State:super::State::ActivationStateEnum,

	/// Why the activation is in this state.
	pub Reason:super::Reason::ActivationReason,
}
