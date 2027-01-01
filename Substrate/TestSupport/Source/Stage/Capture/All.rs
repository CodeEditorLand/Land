//! # TestSupport::Stage::Capture::All: read every captured stage record
//!
//! ## Contract
//!
//! - `Fn() -> Vec<Record>`: clones every captured `Hosted::Stage::Record` in
//!   capture order.
//!
//! ## Limits
//!
//! - Read-only; leaves the capture list untouched.

/// Clone every captured stage record in capture order.
pub fn Fn() -> Vec<Record> {

	super::CAPTURED
		.lock()
		.unwrap_or_else(|Each| Each.into_inner())
		.clone()
}

use Hosted::Stage::Record;
