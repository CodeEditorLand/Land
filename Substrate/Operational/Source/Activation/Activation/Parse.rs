//! # Operational::Activation::Activation::Parse: parse an activation
//!
//! ## Contract
//!
//! - `Parse(<Text>) -> Option<Self>` MUST parse an activation from its
//!   single-line text form.
//!
//! ## Limits
//!
//! - Refuses extra fields, an unknown machine/state/reason or an invalid
//!   activation.

impl super::Struct {

	/// Parse an activation from its single-line text form.
	pub fn Parse(Text:&str) -> Option<Self> {
		let mut Parts = Text.split(':');

		let Cue_Name = Parts.next()?;

		let Machine = super::super::Machine::Enum::Parse(Parts.next()?)?;

		let Guard_Name = Parts.next()?;

		let Allow = match Parts.next()? {
			"true" => true,

			"false" => false,

			_ => return None,
		};

		let State = super::super::State::Enum::Parse(Parts.next()?)?;

		let Reason = super::super::Reason::Enum::Parse(Parts.next()?)?;

		if Parts.next().is_some() {
			return None;
		}

		let Out = Self {
			Cue:super::super::Cue::Struct::New(Cue_Name, Machine),

			Guard:super::super::Guard::Struct::New(Guard_Name, Allow),

			Reason,

			State,
		};

		Out.Check().ok()?;

		Some(Out)
	}
}
