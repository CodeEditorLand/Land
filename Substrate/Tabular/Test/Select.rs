//! # Tabular::Test::Select: predicate filtering and keyed sorting
//!
//! ## Contract
//!
//! - `Select::Select(<Rows>, <Predicate>, <Key>)` MUST keep only rows the
//!   predicate accepts and return them sorted by the projected key.
//! - `Select::Sort_By(<Rows>, <Key>)` MUST sort the slice in place by the
//!   projected key.
//! - Sorting MUST not depend on the original row order for distinct keys.
//!
//! ## Limits
//!
//! - Covers small owned vectors of tuples with string keys; tie ordering,
//!   non-string keys and very large inputs are not tested.
//! - Only the relative order of returned rows is asserted, not the sort
//!   algorithm's stability.
//!
//! Because: `Select` is the shared filter-then-sort tail used by every family
//! reader.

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

use Tabular::Select;
use Tabular::Select::Sort_By;

fn Row(Id:&str, Group:&str) -> (String, String) {
	(String::from(Id), String::from(Group))
}

#[test]
fn Select_Filters_Then_Sorts_By_Projected_Key() {
	let Rows = vec![
		Row("c", "keep"),
		Row("a", "drop"),
		Row("b", "keep"),
		Row("d", "keep"),
	];

	let Out = Select::Select(
		Rows,
		|Each| Each.1 == "keep",
		|Each| Each.0.clone(),
	);

	assert_eq!(
		Out,
		vec![Row("b", "keep"), Row("c", "keep"), Row("d", "keep")]
	);
}

#[test]
fn Select_Ignores_Original_Order_For_Distinct_Keys() {
	let One = vec![Row("b", "keep"), Row("a", "keep"), Row("c", "keep")];

	let Two = vec![Row("c", "keep"), Row("b", "keep"), Row("a", "keep")];

	let First = Select::Select(One, |_| true, |Each| Each.0.clone());

	let Second = Select::Select(Two, |_| true, |Each| Each.0.clone());

	assert_eq!(First, Second);

	assert_eq!(
		First,
		vec![Row("a", "keep"), Row("b", "keep"), Row("c", "keep")]
	);
}

#[test]
fn Sort_By_Sorts_In_Place_And_Handles_Empty_Input() {
	let mut Rows = vec![Row("b", "x"), Row("c", "x"), Row("a", "x")];

	Sort_By(&mut Rows, |Each| Each.0.clone());

	assert_eq!(
		Rows,
		vec![Row("a", "x"), Row("b", "x"), Row("c", "x")]
	);

	let mut Empty:Vec<(String, String)> = Vec::new();

	Sort_By(&mut Empty, |Each| Each.0.clone());

	assert!(Empty.is_empty());

	let mut One = vec![Row("only", "x")];

	Sort_By(&mut One, |Each| Each.0.clone());

	assert_eq!(One, vec![Row("only", "x")]);
}

#[test]
fn Select_Returns_Empty_When_Nothing_Matches() {
	let Out = Select::Select(
		vec![Row("a", "drop")],
		|_| false,
		|Each| Each.0.clone(),
	);

	assert!(Out.is_empty());
}
