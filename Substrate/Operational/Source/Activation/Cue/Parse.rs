//! # Operational::Activation::Cue::Parse: parse a cue
//!
//! ## Contract
//!
//! - `Parse(<Text>) -> Option<Self>` MUST parse a cue from its single-line text
//!   form.
//!
//! ## Limits
//!
//! - Refuses an unknown machine or an invalid cue.

impl super::ActivationCue {
	/// Parse a cue from its single-line text form.
	pub fn Parse(Text:&str) -> Option<Self> {
		let (Name, Machine) = Text.rsplit_once(':')?;

		let Out = Self::New(Name, super::super::Machine::ActivationMachine::Parse(Machine)?);

		Out.Check().ok()?;

		Some(Out)
	}
}
