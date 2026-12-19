//! # Kernel::Test::Position: cursor arithmetic, bounds and forward distance
//!
//! ## Contract
//!
//! - `Position::New(<Index>)` MUST store `<Index>`; `Index()` MUST return it
//!   and `Is_Start()` MUST be true only for 0.
//! - `Next()` MUST step up by one and `Previous()` MUST step down by one;
//!   `Previous()` at 0 MUST be `None` and `Next()` at `usize::MAX` MUST be
//!   `None`.
//! - `Offset(<Delta>)` MUST add positive or negative deltas and MUST refuse a
//!   result below 0 or above `usize::MAX` with `None` (mechanism: `Option`).
//! - `Distance(<Other>)` MUST return `Some(Other - Self)` when `Other >= Self`
//!   and `None` otherwise (mechanism: `Option`).
//!
//! ## Limits
//!
//! - The tests do not cover `Position` values above `usize::MAX - 1` beyond the
//!   single `Next()` boundary case.
//! - The tests assume a `usize` of at least 64 bits for the boundary constants.
//!
//! Because: the checked bounds are the whole point of the type, so both sides
//! of every boundary are pinned here.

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

use Kernel::Position::Position;

#[test]
fn new_and_index_round_trip() {
	let At = Position::New(7);

	assert_eq!(At.Index(), 7);

	assert!(!At.Is_Start());
}

#[test]
fn start_is_zero() {
	assert!(Position::New(0).Is_Start());

	assert!(!Position::New(1).Is_Start());
}

#[test]
fn next_and_previous_step_one() {
	let At = Position::New(2);

	assert_eq!(At.Next(), Some(Position::New(3)));

	assert_eq!(At.Previous(), Some(Position::New(1)));

	assert_eq!(Position::New(0).Previous(), None);

	assert_eq!(Position::New(usize::MAX).Next(), None);
}

#[test]
fn offset_handles_both_directions_and_bounds() {
	let At = Position::New(5);

	assert_eq!(At.Offset(2), Some(Position::New(7)));

	assert_eq!(At.Offset(-2), Some(Position::New(3)));

	assert_eq!(At.Offset(-5), Some(Position::New(0)));

	assert_eq!(At.Offset(-6), None);

	assert_eq!(Position::New(usize::MAX).Offset(1), None);
}

#[test]
fn distance_is_forward_only() {
	let At = Position::New(3);

	assert_eq!(At.Distance(Position::New(8)), Some(5));

	assert_eq!(At.Distance(Position::New(3)), Some(0));

	assert_eq!(At.Distance(Position::New(2)), None);
}
