//! # Hosted::Debounce::Options::Options: delay and pending-key capacity
//!
//! ## Contract
//!
//! - `Delay`: how long an entry stays pending after its latest submission.
//! - `Capacity`: maximum number of distinct pending keys, clamped to at least
//!   one by `New` so a zero request still admits one key.
//! - `New(Delay, Capacity)` builds the options; `Default` is 100 ms and 1024
//!   keys.
//!
//! ## Limits
//!
//! - No per-key delay override, no eviction policy and no maximum delay cap.

use std::time::Duration;

/// Delay and pending-key capacity of one coalescer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Options {
	/// Sliding delay applied after the latest submission for a key.
	pub Delay: Duration,

	/// Maximum distinct pending keys; always at least one after `New`.
	pub Capacity: usize,
}

impl Options {
	/// Builds options, clamping `Capacity` to at least one.
	pub fn New(Delay: Duration, Capacity: usize) -> Self {
		Self { Delay, Capacity: Capacity.max(1) }
	}
}

impl Default for Options {
	fn default() -> Self { Self::New(Duration::from_millis(100), 1024) }
}
