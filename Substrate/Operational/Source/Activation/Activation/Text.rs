//! # Operational::Activation::Activation::Text: the activation's text form
//!
//! ## Contract
//!
//! - `Fn(&Struct) -> String` MUST return the activation's single-line text
//!   form.
//!
//! ## Limits
//!
//! - Six colon-separated fields.

/// The activation's single-line text form.
pub fn Fn(Activation:&super::Struct) -> String {

	format!(
		"{}:{}:{}:{}:{}:{}",

		Activation.Body.Cue.Body.Name,

		super::super::Machine::Name::Fn(&Activation.Body.Cue.Body.Machine),

		Activation.Body.Guard.Body.Name,

		Activation.Body.Guard.Body.Allow,

		super::super::State::Name::Fn(&Activation.Body.State),

		super::super::Reason::Name::Fn(&Activation.Body.Reason)
	)
}
