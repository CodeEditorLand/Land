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

impl super::Struct {

	/// Build a new activation after evaluating its guard.
	pub fn New(
		Cue:super::super::Cue::Struct,

		Guard:super::super::Guard::Struct,
	) -> Self {
		let State = match Guard.Allow {
			true => super::super::State::Enum::Ready,

			false => super::super::State::Enum::Idle,
		};

		let Reason = match Guard.Allow {
			true => super::super::Reason::Enum::Allowed,

			false => super::super::Reason::Enum::Blocked,
		};

		Self { Cue, Guard, Reason, State }
	}
}
