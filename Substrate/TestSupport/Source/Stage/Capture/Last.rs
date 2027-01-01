//! # TestSupport::Stage::Capture::Last: read the last captured stage record
//!
//! ## Contract
//!
//! - `Fn(<Stage>) -> Record`: clones the most recent captured record whose
//!   `Stage` matches, panicking with `stage record <Stage> missing` when
//!   absent.
//!
//! ## Limits
//!
//! - Read-only; leaves the capture list untouched.

/// Clone the most recent captured record for `<Stage>`.
pub fn Fn(Stage: &str) -> Record {
	super::CAPTURED
		.lock()
		.unwrap_or_else(|Each| Each.into_inner())
		.iter()
		.rev()
		.find(|Each| Each.Stage == Stage)
		.cloned()
		.unwrap_or_else(|| panic!("stage record {Stage} missing"))
}

use Hosted::Stage::Record;
