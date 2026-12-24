//! # Reactive::Schedule::Calendar::Civil::Days_From_Civil: civil date to days
//!
//! ## Contract
//!
//! - `Fn(<Year>, <Month>, <Day>) -> i64` MUST return days from the Unix epoch.
//!
//! ## Limits
//!
//! - Proleptic Gregorian arithmetic only.

pub(super) fn Fn(Year:i64, Month:i64, Day:i64) -> i64 {
	let Year = if Month <= 2 { Year - 1 } else { Year };

	let Era = if Year >= 0 { Year } else { Year - 399 } / 400;

	let Yoe = Year - Era * 400;

	Era * 146_097
		+ (Yoe * 365 + Yoe / 4 - Yoe / 100
			+ ((153 * (Month + if Month > 2 { -3 } else { 9 }) + 2) / 5 + Day
				- 1))
		- 719_468
}
