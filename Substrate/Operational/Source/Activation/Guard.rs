//! # Operational::Activation::Guard: a condition that must allow activation
//!
//! ## Contract
//!
//! - `Struct` is the canonical `Carrier::Container<GuardKind>` row: its typed
//!   fields `Name` and `Allow` live in `Body`, its identity is `guard/<text>`
//!   and its provenance lives in the `Operational::Activation` origin.
//! - `New`, `Check`, `Text` and `Parse` live in child modules.
//!
//! ## Limits
//!
//! - A pure value row; no clock or registry.

#[path = "Guard/Check.rs"]
pub mod Check;

#[path = "Guard/New.rs"]
pub mod New;

#[path = "Guard/Parse.rs"]
pub mod Parse;

#[path = "Guard/Text.rs"]
pub mod Text;

/// Typed body of one guard Container row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Body {

	/// The guard name.
	pub Name:String,

	/// Whether the guard allows the activation.
	pub Allow:bool,
}

/// Validates one guard row body: named without key delimiters.
pub fn Validate_Guard(Body:&Body) -> Result<(), String> {

	if Body.Name.is_empty() {
		return Err(String::from("activation guard has no name"));
	}

	if Body.Name.contains(':')

		|| !Evidential::Field::Single_Line::Fn(&Body.Name)

	{
		return Err(String::from(
			"activation guard name contains a colon, tab, newline or \
			 carriage return",
		));
	}

	Ok(())
}

::Carrier::Define_Container_Kind!(GuardKind, "Guard", Body, Validate_Guard);

/// Canonical guard Container row alias.
pub type Struct = ::Carrier::Container<GuardKind>;
