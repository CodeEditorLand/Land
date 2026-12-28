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

impl super::Struct {

	/// Build an activation from its four parts.
	pub fn New_With(
		Cue:super::super::Cue::Struct,

		Guard:super::super::Guard::Struct,

		State:super::super::State::Enum,

		Reason:super::super::Reason::Enum,
	) -> Self {
		Self { Cue, Guard, Reason, State }
	}
}
