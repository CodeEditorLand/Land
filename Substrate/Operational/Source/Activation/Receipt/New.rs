//! # Operational::Activation::Receipt::New: build a receipt
//!
//! ## Contract
//!
//! - `Fn(<Invocation>, <Outcome>, <Evidence>) -> Struct` MUST build a receipt
//!   Container row with its canonical identity and origin.
//!
//! ## Limits
//!
//! - Copies the evidence into an owned `String`.

/// Build a receipt row.
pub fn Fn(
	Invocation:super::super::Invocation::Struct,

	Outcome:super::super::Outcome::ActivationOutcomeEnum,

	Evidence:&str,
) -> super::Struct {

	let mut Row = super::ReceiptKind::Row_Of(
		String::new(),

		super::Body {
			Evidence:Evidence.to_string(),
			Invocation,
			Outcome,
		},
	);

	Row.Origin = ::Carrier::OriginFields {
		Generator:String::from("Operational::Activation"),
		..Default::default()
	};

	let Text = super::Text::Fn(&Row);

	Row.NoticeID = format!("receipt/{Text}");

	Row
}

use ::Carrier::ContainerRow;
