//! # Operational::Activation::Cue::Check: validate a cue
//!
//! ## Contract
//!
//! - `Fn(&Struct) -> Result<(), String>` MUST check that the cue is named
//!   without key delimiters.
//!
//! ## Limits
//!
//! - Refuses an empty name, a colon, or a tab/newline/carriage return.

/// Check that the cue is named without key delimiters.
pub fn Fn(Cue:&super::Struct) -> Result<(), String> {

	super::Validate_Cue(&Cue.Body)
}
