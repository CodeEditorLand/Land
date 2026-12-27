//! # Hosted::Time::Now_Seconds: current wall-clock epoch seconds
//!
//! ## Contract
//!
//! - `Fn() -> u64` MUST return the current wall-clock time in whole seconds
//!   since the Unix epoch, or `0` when the clock is pre-epoch.
//!
//! ## Limits
//!
//! - Truncates sub-second precision; wall-clock, not monotonic.

/// Current wall-clock time in seconds since the Unix epoch.
pub fn Fn() -> u64 {
	std::time::SystemTime::now()
		.duration_since(std::time::UNIX_EPOCH)
		.unwrap_or_default()
		.as_secs()
}
