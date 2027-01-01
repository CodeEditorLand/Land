//! # Reactive::Schedule::Calendar::Convert::Stamp: seconds to ISO-8601 instant
//!
//! ## Contract
//!
//! - `Fn(<Seconds>) -> String` MUST return the ISO-8601 UTC instant for seconds
//!   since the Unix epoch.
//!
//! ## Limits
//!
//! - Whole seconds only.

/// The ISO-8601 UTC instant for seconds since the Unix epoch.
pub fn Fn(Seconds:i64) -> String {

	let Days = Seconds.div_euclid(86_400);

	let Rest = Seconds.rem_euclid(86_400);

	let (Year, Month, Day) = super::super::Civil::Civil_From_Days::Fn(Days);

	format!(
		"{Year:04}-{Month:02}-{Day:02}T{:02}:{:02}:{:02}Z",

		Rest / 3600,

		(Rest % 3600) / 60,

		Rest % 60
	)
}
