//! # Reactive::Test::Schedule: interval, due comparison and ISO-8601 arithmetic
//!
//! ## Contract
//!
//! - `Interval` MUST parse `Every:<seconds>` and `Every:<seconds>@<instant>`
//!   and MUST refuse a missing prefix or a non-numeric interval (mechanism:
//!   `Option`).
//! - `Is_Due` MUST be true for an `Every:<seconds>` with no `@`, MUST compare
//!   an `Every:<seconds>@<instant>` and a bare instant as `<= Now`, and MUST
//!   compare parsed instants so offsets are honoured rather than compared as
//!   raw text.
//! - `Epoch` and `Stamp` MUST round-trip ISO-8601 UTC instants, MUST honour
//!   positive and negative `+HH:MM`/`-HH:MM` offsets, and MUST refuse invalid
//!   calendar fields, clock fields, offsets and extra components (mechanism:
//!   `Option`).
//! - `After` MUST advance an instant by positive or negative seconds and MUST
//!   refuse an unparsable instant.
//!
//! ## Limits
//!
//! - Pure string/time arithmetic only; no store rows, I/O or external clock.
//! - Covers the listed sample instants, offsets, leap years and invalid fields;
//!   arbitrary ISO-8601 extensions are not accepted.
//!
//! Because: schedules are compared and advanced through these pure helpers,
//! so offset handling and refusal of invalid instants are the boundary.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

use Reactive::Schedule::{After, Epoch, Interval, Is_Due, Stamp};

#[test]
fn Interval_Parses_Every_Seconds() {
	assert_eq!(Interval("Every:60"), Some(60));

	assert_eq!(Interval("Every:5@2026-12-21T00:00:00Z"), Some(5));

	assert_eq!(Interval("Every:0"), Some(0));

	assert_eq!(Interval("Once:60"), None);

	assert_eq!(Interval("Every:soon"), None);

	assert_eq!(Interval("Every:"), None);
}

#[test]
fn Is_Due_Compares_Instants_And_Every_Forms() {
	let Now = "2026-12-21T00:00:00Z";

	assert!(Is_Due("2026-12-20T23:59:59Z", Now));

	assert!(Is_Due("2026-12-21T00:00:00Z", Now));

	assert!(!Is_Due("2026-12-21T00:00:01Z", Now));

	assert!(Is_Due("Every:60", Now));

	assert!(Is_Due("Every:60@2026-12-20T23:00:00Z", Now));

	assert!(Is_Due("Every:60@2026-12-21T00:00:00Z", Now));

	assert!(!Is_Due("Every:60@2026-12-21T00:00:01Z", Now));

	assert!(!Is_Due("Every:60@not-an-instant", Now));

	assert!(!Is_Due("not-an-instant", Now));
}

#[test]
fn Is_Due_Honours_Offsets() {
	let Now = "2026-12-21T00:00:00Z";

	// 00:00 at -05:00 is 05:00 UTC, after Now.
	assert!(!Is_Due("2026-12-21T00:00:00-05:00", Now));

	// 00:00 at +05:00 is 19:00 UTC on the previous day, before Now.
	assert!(Is_Due("2026-12-21T00:00:00+05:00", Now));

	// 06:00 at +05:00 is 01:00 UTC, after Now.
	assert!(!Is_Due("2026-12-21T06:00:00+05:00", Now));

	// The same offset rule applies to an Every@instant schedule.
	assert!(!Is_Due("Every:60@2026-12-21T00:00:00-05:00", Now));

	assert!(Is_Due("Every:60@2026-12-21T00:00:00+05:00", Now));
}

#[test]
fn Epoch_And_Stamp_Round_Trip() {
	assert_eq!(Epoch("1970-01-01T00:00:00Z"), Some(0));

	assert_eq!(Epoch("2000-01-01T00:00:00Z"), Some(946_684_800));

	assert_eq!(Epoch("2024-02-29T12:34:56Z"), Some(1_709_210_096));

	assert_eq!(Stamp(0), "1970-01-01T00:00:00Z");

	assert_eq!(Stamp(946_684_800), "2000-01-01T00:00:00Z");

	assert_eq!(Stamp(-1), "1969-12-31T23:59:59Z");

	for Seconds in [0, 1, -1, 946_684_800, 1_709_210_096, 1_800_000_000] {
		assert_eq!(Epoch(&Stamp(Seconds)), Some(Seconds));
	}
}

#[test]
fn Epoch_Honours_Positive_And_Negative_Offsets() {
	let Utc = Epoch("2026-12-21T05:00:00Z");

	assert_eq!(Epoch("2026-12-21T00:00:00-05:00"), Utc);

	assert_eq!(Epoch("2026-12-21T10:30:00+05:30"), Utc);

	assert_eq!(
		Epoch("2026-12-20T18:30:00-10:30"),
		Epoch("2026-12-21T05:00:00Z")
	);

	let Midnight = Epoch("2026-12-21T00:00:00Z");

	assert_eq!(Epoch("2026-12-21T05:00:00+05"), Midnight);

	assert_eq!(Epoch("2026-12-21T05:00:00+0500"), Midnight);

	assert_eq!(
		After("2026-12-21T00:00:00-05:00", 3600),
		Some(String::from("2026-12-21T06:00:00Z"))
	);

	assert_eq!(
		After("2026-12-21T10:30:00+05:30", -3600),
		Some(String::from("2026-12-21T04:00:00Z"))
	);
}

#[test]
fn Epoch_Refuses_Invalid_Instants() {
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

#[test]
fn After_Advances_And_Refuses_Bad_Instants() {

	assert_eq!(
		After("2026-12-31T23:30:00Z", 3600),

		Some(String::from("2027-01-01T00:30:00Z"))
	);

	assert_eq!(
		After("1970-01-01T00:00:00Z", -1),

		Some(String::from("1969-12-31T23:59:59Z"))
	);

	assert_eq!(After("not-an-instant", 60), None);
}
