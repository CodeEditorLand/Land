//! # Operational::Activation::State: the state of one activation
//!
//! ## Contract
//!
//! - `ActivationStateEnum` MUST be the state of one activation: `Idle`, `Ready`, `Active`,
//!   `Suspended`, `Stopped`, `Failed`.
//!
//! ## Limits
//!
//! - A plain closed enum; `Can_Transition`, `Name`, `Parse` and `All` live in
//!   child modules.

#[path = "State/All.rs"]
pub mod All;

#[path = "State/Can_Transition.rs"]
pub mod Can_Transition;

#[path = "State/Name.rs"]
pub mod Name;

#[path = "State/Parse.rs"]
pub mod Parse;

/// The state of one activation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ActivationStateEnum {

	/// No cue has arrived.
	Idle,

	/// A cue arrived and the guard has not refused.
	Ready,

	/// The cell is active.
	Active,

	/// The cell is active but paused.
	Suspended,

	/// The cell finished or was released.
	Stopped,

	/// The cell failed.
	Failed,
}
