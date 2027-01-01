//! # Operational::Activation::Activation::Parse: parse an activation
//!
//! ## Contract
//!
//! - `Fn(<Text>) -> Option<Struct>` MUST parse an activation from its
//!   single-line text form.
//!
//! ## Limits
//!
//! - Refuses extra fields, an unknown machine/state/reason or an invalid
//!   activation.

/// Parse an activation from its single-line text form.
pub fn Fn(Text:&str) -> Option<super::Struct> {

	let mut Parts = Text.split(':');

	let Cue_Name = Parts.next()?;

	let Machine = super::super::Machine::Parse::Fn(Parts.next()?)?;

	let Guard_Name = Parts.next()?;

	let Allow = match Parts.next()? {
		"true" => true,

		"false" => false,

		_ => return None,
	};

	let State = super::super::State::Parse::Fn(Parts.next()?)?;

	let Reason = super::super::Reason::Parse::Fn(Parts.next()?)?;

	if Parts.next().is_some() {
		return None;
	}

	let Out = super::New_With::Fn(
		super::super::Cue::New::Fn(Cue_Name, Machine),

		super::super::Guard::New::Fn(Guard_Name, Allow),

		State,

		Reason,
	);

	super::Check::Fn(&Out).ok()?;

	Some(Out)
}
