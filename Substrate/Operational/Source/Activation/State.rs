//! # Operational::Activation::State: the state of one activation
//!
//! ## Contract
//!
//! - `Enum` MUST be the state of one activation: `Idle`, `Ready`, `Active`,
//!   `Suspended`, `Stopped`, `Failed`.
//!
//! ## Limits
//!
//! - A plain closed enum; `Can_Transition`, `Name`, `Parse` and `All` live in
//!   child modules.

pub mod All;

pub mod Can_Transition;

pub mod Name;

pub mod Parse;

/// The state of one activation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Enum {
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
