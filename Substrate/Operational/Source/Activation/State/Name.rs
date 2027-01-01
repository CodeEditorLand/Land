//! # Operational::Activation::State::Name: the state's lowercase name
//!
//! ## Contract
//!
//! - `Fn(&ActivationStateEnum) -> &'static str` MUST return the declared
//!   lowercase name.
//!
//! ## Limits
//!
//! - One literal per variant.

/// The variant's declared literal.
pub fn Fn(State: &super::ActivationStateEnum) -> &'static str {
	match State {
		super::ActivationStateEnum::Idle => "idle",

		super::ActivationStateEnum::Ready => "ready",

		super::ActivationStateEnum::Active => "active",

		super::ActivationStateEnum::Suspended => "suspended",

		super::ActivationStateEnum::Stopped => "stopped",

		super::ActivationStateEnum::Failed => "failed",
	}
}
