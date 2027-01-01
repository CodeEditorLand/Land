//! # TestSupport::Stage::Capture::Clear: empty the captured stage records
//!
//! ## Contract
//!
//! - `Fn()`: clears every captured `Hosted::Stage::Record`.
//!
//! ## Limits
//!
//! - Leaves the installed sink untouched.

/// Empty the captured stage records.
pub fn Fn() {

	super::CAPTURED
		.lock()
		.unwrap_or_else(|Each| Each.into_inner())
		.clear();
}
