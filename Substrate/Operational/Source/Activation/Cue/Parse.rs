//! # Operational::Activation::Cue::Parse: parse a cue
//!
//! ## Contract
//!
//! - `Fn(<Text>) -> Option<Struct>` MUST parse a cue from its single-line text
//!   form.
//!
//! ## Limits
//!
//! - Refuses an unknown machine or an invalid cue.

/// Parse a cue from its single-line text form.
pub fn Fn(Text:&str) -> Option<super::Struct> {

	let (Name, Machine) = Text.rsplit_once(':')?;

	let Out = super::New::Fn(
		Name,

		super::super::Machine::Parse::Fn(Machine)?,
	);

	super::Check::Fn(&Out).ok()?;

	Some(Out)
}
