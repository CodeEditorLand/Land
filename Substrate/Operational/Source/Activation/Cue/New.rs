//! # Operational::Activation::Cue::New: build a cue
//!
//! ## Contract
//!
//! - `Fn(<Name>, <Machine>) -> Struct` MUST build a cue Container row for one
//!   machine with its canonical identity and origin.
//!
//! ## Limits
//!
//! - Copies the name into an owned `String`.

/// Build a cue row for one machine.
pub fn Fn(
	Name: &str,

	Machine: super::super::Machine::ActivationMachine,
) -> super::Struct {
	let Body = super::Body { Machine, Name: Name.to_string() };

	let mut Row = super::CueKind::Row_Of(
		format!(
			"cue/{}:{}",
			Body.Name,
			super::super::Machine::Name::Fn(&Body.Machine)
		),
		Body,
	);

	Row.Origin = ::Carrier::OriginFields {
		Generator: String::from("Operational::Activation"),
		..Default::default()
	};

	Row
}

use ::Carrier::ContainerRow;
