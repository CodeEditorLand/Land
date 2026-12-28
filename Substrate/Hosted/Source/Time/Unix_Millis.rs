//! # Hosted::Time::Unix_Millis: timestamp to epoch milliseconds
//!
//! ## Contract
//!
//! - `Fn(<Time>) -> u64` MUST return the whole milliseconds since the Unix
//!   epoch, or `0` when the timestamp is before the epoch.
//!
//! ## Limits
//!
//! - Truncates sub-millisecond precision.

/// Whole milliseconds since the Unix epoch for `Time`, or `0` pre-epoch.
pub fn Fn(Time:std::time::SystemTime) -> u64 {

	Time.duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_millis()

		as u64
}
