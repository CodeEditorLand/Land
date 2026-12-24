//! # Reactive::Schedule::Calendar::Civil::Civil_From_Days: days to civil date
//!
//! ## Contract
//!
//! - `Fn(<Days>) -> (i64, i64, i64)` MUST return the civil year, month and day.
//!
//! ## Limits
//!
//! - Proleptic Gregorian arithmetic only.

pub(super) fn Fn(Days:i64) -> (i64, i64, i64) {
	let Z = Days + 719_468;

	let Era = if Z >= 0 { Z } else { Z - 146_096 } / 146_097;

	let Doe = Z - Era * 146_097;

	let Yoe = (Doe - Doe / 1460 + Doe / 36_524 - Doe / 146_096) / 365;

	let Year = Yoe + Era * 400;

	let Doy = Doe - (365 * Yoe + Yoe / 4 - Yoe / 100);

	let Mp = (5 * Doy + 2) / 153;

	let Day = Doy - (153 * Mp + 2) / 5 + 1;

	let Month = Mp + if Mp < 10 { 3 } else { -9 };

	(if Month <= 2 { Year + 1 } else { Year }, Month, Day)
}
