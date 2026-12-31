//! # Operational::Activation::Activation::New_With: build from four parts
//!
//! ## Contract
//!
//! - `New_With(<Cue>, <Guard>, <State>, <Reason>) -> Self` MUST build an
//!   activation from its four parts.
//!
//! ## Limits
//!
//! - Does not validate the combination; callers call `Check`.

impl super::ActivationActivation {
	/// Build an activation from its four parts.
	pub fn New_With(
		Cue:super::super::Cue::ActivationCue,

		Guard:super::super::Guard::ActivationGuard,

		State:super::super::State::ActivationStateEnum,

		Reason:super::super::Reason::ActivationReason,
	) -> Self {
		Self { Cue, Guard, Reason, State }
	}
}
