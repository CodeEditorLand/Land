//! # Operational::Activation::Guard::Check: validate a guard
//!
//! ## Contract
//!
//! - `Fn(&Struct) -> Result<(), String>` MUST check that the guard is named
//!   without key delimiters.
//!
//! ## Limits
//!
//! - Refuses an empty name, a colon, or a tab/newline/carriage return.

/// Check that the guard is named without key delimiters.
pub fn Fn(Guard: &super::Struct) -> Result<(), String> {
	super::Validate_Guard(&Guard.Body)
}
