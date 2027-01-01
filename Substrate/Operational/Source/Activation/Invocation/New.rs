//! # Operational::Activation::Invocation::New: start the first attempt
//!
//! ## Contract
//!
//! - `Fn(<Activation>) -> Struct` MUST start the first invocation attempt for
//!   an activation Container row.
//!
//! ## Limits
//!
//! - Attempt starts at one.

/// Start the first invocation attempt for an activation row.
pub fn Fn(
	Activation: super::super::super::Lifecycle::Activation::Struct,
) -> super::Struct {
	let mut Row = super::InvocationKind::Row_Of(
		String::new(),
		super::Body { Activation, Attempt: 1 },
	);

	Row.Origin = ::Carrier::OriginFields {
		Generator: String::from("Operational::Activation"),
		..Default::default()
	};

	let Text = super::Text::Fn(&Row);

	Row.NoticeID = format!("invocation/{Text}");

	Row
}

use ::Carrier::ContainerRow;
