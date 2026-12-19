//! # Kernel::Test::Group: empty group, push, lookup and slice construction
//!
//! ## Contract
//!
//! - `Group::Empty()` MUST have `Count()` 0, `Is_Empty()` true and `At(0)`
//!   `None`.
//! - `Push(<Item>)` MUST increase the count and preserve insertion order;
//!   `At(<Index>)` MUST return `None` past the end (mechanism: `Option`).
//! - `Iter()` MUST yield items in insertion order.
//! - `From_Slice(<Slice>)` MUST contain every item and `Contains(&<Item>)` MUST
//!   match by equality.
//! - `New(<Items>)` MUST keep the given items.
//!
//! ## Limits
//!
//! - Tests only `u32` and string slices; it does not cover removal, sorting or
//!   large groups.
//!
//! Because: ordering and out-of-range lookup are the properties callers rely
//! on.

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

use Kernel::Group::Group;

#[test]
fn empty_group_has_count_zero() {
	let Item:Group<u32> = Group::Empty();

	assert_eq!(Item.Count(), 0);

	assert!(Item.Is_Empty());

	assert_eq!(Item.At(0), None);
}

#[test]
fn push_increases_count_and_preserves_order() {
	let mut Item:Group<u32> = Group::Empty();

	Item.Push(2);

	Item.Push(1);

	assert_eq!(Item.Count(), 2);

	assert_eq!(Item.At(0), Some(&2));

	assert_eq!(Item.At(1), Some(&1));

	assert_eq!(Item.At(2), None);

	assert_eq!(Item.Iter().copied().collect::<Vec<_>>(), vec![2, 1]);
}

#[test]
fn contains_finds_equal_items() {
	let Item = Group::From_Slice(&["a", "b"]);

	assert!(Item.Contains(&"a"));

	assert!(!Item.Contains(&"c"));
}

#[test]
fn new_keeps_the_given_items() {
	let Item = Group::New(vec![String::from("x")]);

	assert_eq!(Item.Count(), 1);

	assert!(!Item.Is_Empty());
}
