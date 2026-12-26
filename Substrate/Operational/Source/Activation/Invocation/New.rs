//! # Operational::Activation::Invocation::New: start the first attempt
//!
//! ## Contract
//!
//! - `New(<Activation>) -> Self` MUST start the first invocation attempt for an
//!   activation.
//!
//! ## Limits
//!
//! - Attempt starts at one.

impl super::Struct {

	/// Start the first invocation attempt for an activation.
	pub fn New(
		Activation:super::super::super::Lifecycle::Activation::Struct,
	) -> Self {
		Self { Activation, Attempt:1 }
	}
}
