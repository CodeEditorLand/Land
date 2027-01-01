//! # Operational::Activation::Receipt::Passed: whether the invocation passed
//!
//! ## Contract
//!
//! - `Fn(&Struct) -> bool` MUST report whether the invocation succeeded.
//!
//! ## Limits
//!
//! - Only `Completed` passes.

/// Whether the invocation succeeded.
pub fn Fn(Receipt: &super::Struct) -> bool {
	Receipt.Body.Outcome
		== super::super::Outcome::ActivationOutcomeEnum::Completed
}
