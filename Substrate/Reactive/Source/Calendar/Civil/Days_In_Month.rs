//! # Reactive::Schedule::Calendar::Civil::Days_In_Month: days in a month
//!
//! ## Contract
//!
//! - `Fn(<Year>, <Month>) -> i64` MUST return the day count, honouring leap
//!   years.
//!
//! ## Limits
//!
//! - An out-of-range month yields zero.

pub(super) fn Fn(Year:i64, Month:i64) -> i64 {
	match Month {
		1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,

		4 | 6 | 9 | 11 => 30,

		2 => {
			if (Year % 4 == 0 && Year % 100 != 0) || Year % 400 == 0 {
				29
			} else {
				28
			}
		},

		_ => 0,
	}
}
