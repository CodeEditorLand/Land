//! # Operational::Activation::Guard::New: build a guard decision
//!
//! ## Contract
//!
//! - `Fn(<Name>, <Allow>) -> Struct` MUST build a guard Container row with its
//!   canonical identity and origin.
//!
//! ## Limits
//!
//! - Copies the name into an owned `String`.

/// Build a guard decision row.
pub fn Fn(Name: &str, Allow: bool) -> super::Struct {
	let Body = super::Body { Allow, Name: Name.to_string() };

	let mut Row = super::GuardKind::Row_Of(
		format!("guard/{}:{}", Body.Name, Body.Allow),
		Body,
	);

	Row.Origin = ::Carrier::OriginFields {
		Generator: String::from("Operational::Activation"),
		..Default::default()
	};

	Row
}

use ::Carrier::ContainerRow;
