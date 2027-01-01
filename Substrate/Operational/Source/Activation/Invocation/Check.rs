//! # Operational::Activation::Invocation::Check: validate an invocation
//!
//! ## Contract
//!
//! - `Fn(&Struct) -> Result<(), String>` MUST check that the invocation is for
//!   a valid activation and a real attempt.
//!
//! ## Limits
//!
//! - Refuses attempt zero.

/// Check that the invocation is for a valid activation and a real attempt.
pub fn Fn(Invocation: &super::Struct) -> Result<(), String> {
	super::Validate_Invocation(&Invocation.Body)
}
