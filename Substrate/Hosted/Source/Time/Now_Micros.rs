//! # Hosted::Time::Now_Micros: current wall-clock epoch microseconds
//!
//! ## Contract
//!
//! - `Fn() -> u128` MUST return the current wall-clock time in whole
//!   microseconds since the Unix epoch, or `0` when the clock is pre-epoch.
//!
//! ## Limits
//!
//! - Truncates sub-microsecond precision; wall-clock, not monotonic.

/// Current wall-clock time in microseconds since the Unix epoch.
pub fn Fn() -> u128 {
	std::time::SystemTime::now()
		.duration_since(std::time::UNIX_EPOCH)
		.unwrap_or_default()
		.as_micros()
}
