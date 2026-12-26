//! # Operational::Activation::Receipt::New: build a receipt
//!
//! ## Contract
//!
//! - `New(<Invocation>, <Outcome>, <Evidence>) -> Self` MUST build a receipt.
//!
//! ## Limits
//!
//! - Copies the evidence into an owned `String`.

impl super::Struct {

	/// Build a receipt.
	pub fn New(
		Invocation:super::super::Invocation::Struct,

		Outcome:super::super::Outcome::Enum,

		Evidence:&str,
	) -> Self {
		Self { Evidence:Evidence.to_string(), Invocation, Outcome }
	}
}
