//! # Operational::Activation::Receipt::New: build a receipt
//!
//! ## Contract
//!
//! - `New(<Invocation>, <Outcome>, <Evidence>) -> Self` MUST build a receipt.
//!
//! ## Limits
//!
//! - Copies the evidence into an owned `String`.

impl super::ActivationReceipt {
	/// Build a receipt.
	pub fn New(
		Invocation:super::super::Invocation::ActivationInvocation,

		Outcome:super::super::Outcome::ActivationOutcomeEnum,

		Evidence:&str,
	) -> Self {
		Self { Evidence:Evidence.to_string(), Invocation, Outcome }
	}
}
