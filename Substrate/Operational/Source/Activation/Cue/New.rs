//! # Operational::Activation::Cue::New: build a cue
//!
//! ## Contract
//!
//! - `New(<Name>, <Machine>) -> Self` MUST build a cue for one machine.
//!
//! ## Limits
//!
//! - Copies the name into an owned `String`.

impl super::ActivationCue {
	/// Build a cue for one machine.
	pub fn New(Name:&str, Machine:super::super::Machine::ActivationMachine) -> Self {
		Self { Machine, Name:Name.to_string() }
	}
}
