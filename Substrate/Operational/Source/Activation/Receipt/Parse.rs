//! # Operational::Activation::Receipt::Parse: parse a receipt
//!
//! ## Contract
//!
//! - `Fn(<Text>) -> Option<Struct>` MUST parse a receipt from its canonical
//!   text.
//!
//! ## Limits
//!
//! - Requires exactly nine colon-separated parts.

/// Parse a receipt from its canonical text.
pub fn Fn(Text:&str) -> Option<super::Struct> {

	let Parts:Vec<&str> = Text.splitn(9, ':').collect();

	if Parts.len() != 9 {
		return None;
	}

	let Invocation_Text = Parts[..7].join(":");

	let Out = super::New::Fn(
		super::super::Invocation::Parse::Fn(&Invocation_Text)?,

		super::super::Outcome::Parse::Fn(Parts[7])?,

		Parts[8],
	);

	super::Check::Fn(&Out).ok()?;

	Some(Out)
}
