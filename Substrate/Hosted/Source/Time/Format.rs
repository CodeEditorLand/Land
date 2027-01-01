//! # Hosted::Time::Format: UTC and fixed-offset local timestamp formatting
//!
//! ## Contract
//!
//! - `UTC_Millis(Millis) -> String`: formats non-negative Unix epoch
//!   milliseconds as `YYYY-MM-DDTHH:MM:SS.mmmZ` without reading the host
//!   timezone.
//! - `Local_Millis(Millis, Offset_Minutes) -> String`: formats the same instant
//!   in a fixed UTC offset (`-1439..=1439` minutes, clamped), yielding
//!   `YYYY-MM-DDTHH:MM:SS.mmm+HH:MM` or `-HH:MM`; offset `0` renders `+00:00`.
//! - `Offset_Text(Offset_Minutes) -> String`: renders the offset suffix alone
//!   (`+02:00`, `-05:00`, `+00:00`).
//!
//! ## Limits
//!
//! - Fixed explicit offsets only: daylight-saving transitions and the host's
//!   ambient timezone are not consulted, so callers that need the system offset
//!   pass it in from their platform layer.
//! - No locale month names or parsing; this is the canonical sortable timestamp
//!   shape shared by logs and reports.
//! - Negative epoch milliseconds are not representable; `0` is the earliest
//!   instant.

/// Formats epoch milliseconds as UTC RFC 3339 with millisecond precision.
pub fn UTC_Millis(Millis: u64) -> String { Format_With_Offset(Millis, 0, true) }

/// Formats epoch milliseconds in a fixed offset from UTC in minutes.
pub fn Local_Millis(Millis: u64, Offset_Minutes: i32) -> String {
	Format_With_Offset(Millis, Offset_Minutes.clamp(-1439, 1439), false)
}

/// Renders a fixed UTC offset as `+HH:MM` or `-HH:MM`.
pub fn Offset_Text(Offset_Minutes: i32) -> String {
	let Offset = Offset_Minutes.clamp(-1439, 1439);

	let Sign = if Offset < 0 { '-' } else { '+' };

	let Absolute = Offset.unsigned_abs();

	format!("{Sign}{:02}:{:02}", Absolute / 60, Absolute % 60)
}

/// Formats one instant with an explicit offset and UTC/local suffix choice.
fn Format_With_Offset(Millis: u64, Offset_Minutes: i32, UTC: bool) -> String {
	let Shifted = i128::from(Millis) + i128::from(Offset_Minutes) * 60_000;

	let Seconds = Shifted.div_euclid(1000);

	let Sub_Millis = Shifted.rem_euclid(1000);

	let Days = Seconds.div_euclid(86_400);

	let Seconds_Of_Day = Seconds.rem_euclid(86_400);

	let Hour = Seconds_Of_Day / 3600;

	let Minute = (Seconds_Of_Day % 3600) / 60;

	let Second = Seconds_Of_Day % 60;

	let (Year, Month, Day) = Civil_From_Days(Days);

	let Suffix =
		if UTC { "Z".to_string() } else { Offset_Text(Offset_Minutes) };

	format!(
		"{Year:04}-{Month:02}-{Day:02}T{Hour:02}:{Minute:02}:{Second:02}.{Sub_Millis:03}{Suffix}"
	)
}

/// Converts days since 1970-01-01 to a proleptic Gregorian `(Year, Month,
/// Day)`.
fn Civil_From_Days(Days: i128) -> (i128, i128, i128) {
	let Z = Days + 719_468;

	let Era = Z.div_euclid(146_097);

	let Day_Of_Era = Z.rem_euclid(146_097);

	let Year_Of_Era = (Day_Of_Era - Day_Of_Era / 1460 + Day_Of_Era / 36_524
		- Day_Of_Era / 146_096)
		/ 365;

	let Year = Year_Of_Era + Era * 400;

	let Day_Of_Year =
		Day_Of_Era - (365 * Year_Of_Era + Year_Of_Era / 4 - Year_Of_Era / 100);

	let Month_Part = (5 * Day_Of_Year + 2) / 153;

	let Day = Day_Of_Year - (153 * Month_Part + 2) / 5 + 1;

	let Month = if Month_Part < 10 { Month_Part + 3 } else { Month_Part - 9 };

	let Year = Year + i128::from(Month <= 2);

	(Year, Month, Day)
}
