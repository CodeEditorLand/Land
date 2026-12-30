//! # Reactive::Test::Schedule::Epoch_Refuses_Invalid_Instants: invalid instants
//!
//! ## Contract
//!
//! - `Calendar::Convert::Epoch::Fn` MUST refuse invalid calendar fields, clock
//!   fields, offsets and extra components (mechanism: `Option`).
//!
//! ## Limits
//!
//! - The listed invalid samples and two leap-day samples only.

#[test]
fn Fn() {

	for Bad in [
		"",

		"not-an-instant",

		"2026-13-01T00:00:00Z",

		"2026-00-01T00:00:00Z",

		"2026-12-32T00:00:00Z",

		"2026-12-00T00:00:00Z",

		"2023-02-29T00:00:00Z",

		"1900-02-29T00:00:00Z",

		"2026-04-31T00:00:00Z",

		"2026-12-21T24:00:00Z",

		"2026-12-21T00:60:00Z",

		"2026-12-21T00:00:60Z",

		"2026-12-21T00:00:00:01Z",

		"2026-12-21-05T00:00:00Z",

		"2026-12-21T00:00:00+24:00",

		"2026-12-21T00:00:00+05:60",

		"2026-12-21T00:00:00+5",

		"2026-12-21T00:00:00+05:0",

		"2026-12-21T00:00:00+05:00:00",
	] {
		assert_eq!(Epoch(Bad), None, "`{Bad}` is refused");
	}

	assert!(Epoch("2024-02-29T00:00:00Z").is_some());

	assert!(Epoch("2000-02-29T00:00:00Z").is_some());
}

use Reactive::Schedule::Calendar::Convert::Epoch::Fn as Epoch;
