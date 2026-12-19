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

use Kernel::Container::Container;

#[test]
fn empty_and_full_round_trip() {
	let Empty:Container<u8> = Container::Empty();

	assert!(Empty.Is_Empty());

	assert_eq!(Empty.Get(), None);

	let Full = Container::Full(7u8);

	assert!(!Full.Is_Empty());

	assert_eq!(Full.Get(), Some(&7));
}

#[test]
fn new_maps_option() {
	assert_eq!(Container::New(None::<u8>), Container::Empty::<u8>());

	assert_eq!(Container::New(Some(3u8)), Container::Full(3u8));
}

#[test]
fn take_consumes_the_value() {
	assert_eq!(
		Container::Full(String::from("a")).Take(),
		Some(String::from("a"))
	);

	assert_eq!(Container::<String>::Empty().Take(), None);
}

#[test]
fn map_keeps_empty_and_changes_full() {
	let Mapped = Container::Full(2u8).Map(|Each| Each + 1);

	assert_eq!(Mapped, Container::Full(3u8));

	let Empty = Container::<u8>::Empty().Map(|Each| Each + 1);

	assert_eq!(Empty, Container::Empty());
}
