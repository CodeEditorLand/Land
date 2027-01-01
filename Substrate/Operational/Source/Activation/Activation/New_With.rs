//! # Operational::Activation::Activation::New_With: build from four parts
//!
//! ## Contract
//!
//! - `Fn(<Cue>, <Guard>, <State>, <Reason>) -> Struct` MUST build an
//!   activation Container row from its four parts with its canonical identity
//!   and origin.
//!
//! ## Limits
//!
//! - Does not validate the combination; callers call `Check`.

/// Build an activation row from its four parts.
pub fn Fn(
	Cue:super::super::Cue::Struct,

	Guard:super::super::Guard::Struct,

	State:super::super::State::ActivationStateEnum,

	Reason:super::super::Reason::ActivationReason,
) -> super::Struct {

	let mut Row = super::ActivationKind::Row_Of(
		String::new(),

		super::Body { Cue, Guard, Reason, State },
	);

	Row.Origin = ::Carrier::OriginFields {
		Generator:String::from("Operational::Activation"),
		..Default::default()
	};

	let Text = super::Text::Fn(&Row);

	Row.NoticeID = format!("activation/{Text}");

	Row
}

use ::Carrier::ContainerRow;
