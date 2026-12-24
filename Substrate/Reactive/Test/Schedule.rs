//! # Reactive::Test::Schedule: interval, due comparison and ISO-8601 arithmetic
//!
//! ## Contract
//!
//! - `Interval::Fn` MUST parse `Every:<seconds>` and
//!   `Every:<seconds>@<instant>` and MUST refuse a missing prefix or a
//!   non-numeric interval (mechanism: `Option`).
//! - `Due::Is_Due::Fn` MUST be true for an `Every:<seconds>` with no `@`, MUST
//!   compare an `Every:<seconds>@<instant>` and a bare instant as `<= Now`, and
//!   MUST compare parsed instants so offsets are honoured rather than compared
//!   as raw text.
//! - `Calendar::Convert::Epoch::Fn` and `Calendar::Convert::Stamp::Fn` MUST
//!   round-trip ISO-8601 UTC instants, MUST honour positive and negative
//!   `+HH:MM`/`-HH:MM` offsets, and MUST refuse invalid calendar fields, clock
//!   fields, offsets and extra components (mechanism: `Option`).
//! - `Due::After::Fn` MUST advance an instant by positive or negative seconds
//!   and MUST refuse an unparsable instant.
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

#[path = "Schedule/After_Advances_And_Refuses_Bad_Instants.rs"]
mod After_Advances_And_Refuses_Bad_Instants;

#[path = "Schedule/Epoch_And_Stamp_Round_Trip.rs"]
mod Epoch_And_Stamp_Round_Trip;

#[path = "Schedule/Epoch_Honours_Positive_And_Negative_Offsets.rs"]
mod Epoch_Honours_Positive_And_Negative_Offsets;

#[path = "Schedule/Epoch_Refuses_Invalid_Instants.rs"]
mod Epoch_Refuses_Invalid_Instants;

#[path = "Schedule/Interval_Parses_Every_Seconds.rs"]
mod Interval_Parses_Every_Seconds;

#[path = "Schedule/Is_Due_Compares_Instants_And_Every_Forms.rs"]
mod Is_Due_Compares_Instants_And_Every_Forms;

#[path = "Schedule/Is_Due_Honours_Offsets.rs"]
mod Is_Due_Honours_Offsets;
