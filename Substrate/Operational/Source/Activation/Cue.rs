//! # Operational::Activation::Cue: a request to activate a cell
//!
//! ## Contract
//!
//! - `Struct` is the canonical `Carrier::Container<CueKind>` row: its typed
//!   fields `Name` and `Machine` live in `Body`, its identity is `cue/<text>`
//!   and its provenance lives in the `Operational::Activation` origin.
//! - `New`, `Check`, `Text` and `Parse` live in child modules.
//!
//! ## Limits
//!
//! - A pure value row; no clock or registry.

#[path = "Cue/Check.rs"]
pub mod Check;

#[path = "Cue/New.rs"]
pub mod New;

#[path = "Cue/Parse.rs"]
pub mod Parse;

#[path = "Cue/Text.rs"]
pub mod Text;

/// Typed body of one cue Container row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Body {

	/// The cue name.
	pub Name:String,

	/// The machine that received it.
	pub Machine:super::Machine::ActivationMachine,
}

/// Validates one cue row body: named without key delimiters.
pub fn Validate_Cue(Body:&Body) -> Result<(), String> {

	if Body.Name.is_empty() {
		return Err(String::from("activation cue has no name"));
	}

	if Body.Name.contains(':')

		|| !Evidential::Field::Single_Line::Fn(&Body.Name)

	{
		return Err(String::from(
			"activation cue name contains a colon, tab, newline or \
			 carriage return",
		));
	}

	Ok(())
}

::Carrier::Define_Container_Kind!(CueKind, "Cue", Body, Validate_Cue);

/// Canonical cue Container row alias.
pub type Struct = ::Carrier::Container<CueKind>;
