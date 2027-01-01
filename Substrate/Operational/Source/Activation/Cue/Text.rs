//! # Operational::Activation::Cue::Text: the cue's text form
//!
//! ## Contract
//!
//! - `Fn(&Struct) -> String` MUST return the cue's single-line text form.
//!
//! ## Limits
//!
//! - `Name:Machine`.

/// The cue's single-line text form.
pub fn Fn(Cue: &super::Struct) -> String {
	format!(
		"{}:{}",
		Cue.Body.Name,
		super::super::Machine::Name::Fn(&Cue.Body.Machine)
	)
}
