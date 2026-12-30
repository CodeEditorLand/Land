//! # Hosted::Time::Unix_Millis: timestamp to epoch milliseconds
//!
//! ## Contract
//!
//! - `Fn(<Time>) -> u64` MUST return the whole milliseconds since the Unix
//!   epoch, or `0` when the timestamp is before the epoch.
//! - `Checked(<Time>) -> Option<u64>` returns `None` before the epoch so a
//!   caller that needs to distinguish a pre-epoch timestamp from the epoch can
//!   keep its own fallback; the conversion still lives here.
//!
//! ## Limits
//!
//! - Truncates sub-millisecond precision.

/// Whole milliseconds since the Unix epoch for `Time`, or `0` pre-epoch.
pub fn Fn(Time:std::time::SystemTime) -> u64 {

	Time.duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_millis()

		as u64
}

/// Whole milliseconds since the Unix epoch for `Time`, or `None` pre-epoch.
pub fn Checked(Time:std::time::SystemTime) -> Option<u64> {

	Time.duration_since(std::time::UNIX_EPOCH)
		.ok()
		.map(|Each| Each.as_millis() as u64)
}
