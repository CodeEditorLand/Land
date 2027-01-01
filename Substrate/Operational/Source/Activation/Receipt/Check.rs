//! # Operational::Activation::Receipt::Check: validate a receipt
//!
//! ## Contract
//!
//! - `Fn(&Struct) -> Result<(), String>` MUST check that the receipt names
//!   its evidence and a valid attempt.
//!
//! ## Limits
//!
//! - Refuses empty or multi-line evidence.

/// Check that the receipt names its evidence and a valid attempt.
pub fn Fn(Receipt:&super::Struct) -> Result<(), String> {

	super::Validate_Receipt(&Receipt.Body)
}
