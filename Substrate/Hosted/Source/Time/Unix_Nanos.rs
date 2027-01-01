//! # Hosted::Time::Unix_Nanos: timestamp to epoch nanoseconds
//!
//! ## Contract
//!
//! - `Fn(<Time>) -> u128` MUST return the whole nanoseconds since the Unix
//!   epoch, or `0` when the timestamp is before the epoch.
//! - `Checked(<Time>) -> Option<u128>` returns `None` before the epoch so a
//!   caller that needs to distinguish a pre-epoch timestamp from the epoch can
//!   keep its own fallback; the conversion still lives here.
//!
//! ## Limits
//!
//! - Truncates sub-nanosecond precision.

/// Whole nanoseconds since the Unix epoch for `Time`, or `0` pre-epoch.
pub fn Fn(Time: std::time::SystemTime) -> u128 {
	Time.duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_nanos()
}

/// Whole nanoseconds since the Unix epoch for `Time`, or `None` pre-epoch.
pub fn Checked(Time: std::time::SystemTime) -> Option<u128> {
	Time.duration_since(std::time::UNIX_EPOCH).ok().map(|Each| Each.as_nanos())
}
