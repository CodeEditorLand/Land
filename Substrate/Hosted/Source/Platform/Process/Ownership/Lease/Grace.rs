//! # Hosted::Platform::Process::Ownership::Lease::Grace: grace used by Unix termination

impl super::Struct {
	/// Grace used by Unix termination.
	pub fn Grace(&self) -> Duration { self.Grace }
}

use std::time::Duration;
