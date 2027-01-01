//! # Reactive::Schedule::Due::After: advance an ISO-8601 UTC instant
//!
//! ## Contract
//!
//! - `Fn(<At>, <Seconds>) -> Option<String>` MUST advance an ISO-8601 UTC
//!   instant by seconds.
//!
//! ## Limits
//!
//! - An unparsable instant yields `None`.

/// `At` advanced by `Seconds`, when `At` is an ISO-8601 UTC instant
/// (`YYYY-MM-DDTHH:MM:SSZ`, optional `+HH:MM` offset).
pub fn Fn(At: &str, Seconds: i64) -> Option<String> {
	super::super::Calendar::Convert::Epoch::Fn(At)
		.map(|Base| super::super::Calendar::Convert::Stamp::Fn(Base + Seconds))
}
