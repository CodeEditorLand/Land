//! # Operational::Activation::Activation::New: build an activation
//!
//! ## Contract
//!
//! - `Fn(<Cue>, <Guard>) -> Struct` MUST build a new activation row after
//!   evaluating its guard.
//!
//! ## Limits
//!
//! - A refusing guard yields `Idle`/`Blocked`; an allowing guard yields
//!   `Ready`/`Allowed`.

/// Build a new activation row after evaluating its guard.
pub fn Fn(
	Cue: super::super::Cue::Struct,

	Guard: super::super::Guard::Struct,
) -> super::Struct {
	let State = match Guard.Body.Allow {
		true => super::super::State::ActivationStateEnum::Ready,

		false => super::super::State::ActivationStateEnum::Idle,
	};

	let Reason = match Guard.Body.Allow {
		true => super::super::Reason::ActivationReason::Allowed,

		false => super::super::Reason::ActivationReason::Blocked,
	};

	super::New_With::Fn(Cue, Guard, State, Reason)
}
