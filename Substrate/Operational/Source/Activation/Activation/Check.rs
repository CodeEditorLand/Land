//! # Operational::Activation::Activation::Check: validate an activation
//!
//! ## Contract
//!
//! - `Fn(&Struct) -> Result<(), String>` MUST check that the activation names
//!   its cue and guard and that state and reason agree.
//!
//! ## Limits
//!
//! - Refuses idle+allowed and ready+blocked combinations.

/// Check that the activation names its cue and guard.
pub fn Fn(Activation:&super::Struct) -> Result<(), String> {

	super::Validate_Activation(&Activation.Body)
}
