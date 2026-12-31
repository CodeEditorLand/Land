//! # Operational::Activation::Activation::New: build an activation
//!
//! ## Contract
//!
//! - `New(<Cue>, <Guard>) -> Self` MUST build a new activation after evaluating
//!   its guard.
//!
//! ## Limits
//!
//! - A refusing guard yields `Idle`/`Blocked`; an allowing guard yields
//!   `Ready`/`Allowed`.

impl super::ActivationActivation {
	/// Build a new activation after evaluating its guard.
	pub fn New(
		Cue:super::super::Cue::ActivationCue,

		Guard:super::super::Guard::ActivationGuard,
	) -> Self {
		let State = match Guard.Allow {
			true => super::super::State::ActivationStateEnum::Ready,

			false => super::super::State::ActivationStateEnum::Idle,
		};

		let Reason = match Guard.Allow {
			true => super::super::Reason::ActivationReason::Allowed,

			false => super::super::Reason::ActivationReason::Blocked,
		};

		Self { Cue, Guard, Reason, State }
	}
}
