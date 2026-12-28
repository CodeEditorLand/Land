//! # Hosted::Time::Unix_Nanos: timestamp to epoch nanoseconds
//!
//! ## Contract
//!
//! - `Fn(<Time>) -> u128` MUST return the whole nanoseconds since the Unix
//!   epoch, or `0` when the timestamp is before the epoch.
//!
//! ## Limits
//!
//! - Truncates sub-nanosecond precision.

/// Whole nanoseconds since the Unix epoch for `Time`, or `0` pre-epoch.
pub fn Fn(Time:std::time::SystemTime) -> u128 {

	Time.duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_nanos()
}
