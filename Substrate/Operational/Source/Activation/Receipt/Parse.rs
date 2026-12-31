//! # Operational::Activation::Receipt::Parse: parse a receipt
//!
//! ## Contract
//!
//! - `Parse(<Text>) -> Option<Self>` MUST parse a receipt from its canonical
//!   text.
//!
//! ## Limits
//!
//! - Requires exactly nine colon-separated parts.

impl super::ActivationReceipt {
	/// Parse a receipt from its canonical text.
	pub fn Parse(Text:&str) -> Option<Self> {
		let Parts:Vec<&str> = Text.splitn(9, ':').collect();

		if Parts.len() != 9 {
			return None;
		}

		let Invocation_Text = Parts[..7].join(":");

		let Out = Self::New(
			super::super::Invocation::ActivationInvocation::Parse(&Invocation_Text)?,
			super::super::Outcome::ActivationOutcomeEnum::Parse(Parts[7])?,
			Parts[8],
		);

		Out.Check().ok()?;

		Some(Out)
	}
}
