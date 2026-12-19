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
