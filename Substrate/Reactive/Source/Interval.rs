//! # Reactive::Schedule::Interval: parse an interval from a schedule time
//!
//! ## Contract
//!
//! - `Fn(<At>) -> Option<i64>` MUST parse `Every:<seconds>` or
//!   `Every:<seconds>@<instant>` and return the seconds.
//!
//! ## Limits
//!
//! - A missing prefix or a non-numeric interval yields `None`.

/// The interval of an `Every:<seconds>` (or `Every:<seconds>@<instant>`) time.
pub fn Fn(At: &str) -> Option<i64> {

	At.strip_prefix("Every:")?.split('@').next()?.parse::<i64>().ok()
}
