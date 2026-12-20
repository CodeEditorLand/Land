//! # Operational::Test::Reduce: pure in-memory reducers over record lists
//!
//! ## Contract
//!
//! - `By_Key` MUST sort rows by key, keep one row per key (the first in the
//!   sorted order) and MUST be deterministic for the same input rows.
//! - `Referrers` MUST count distinct referrer files, excluding the declaring
//!   file, regardless of duplicate entries in the input.
//!
//! ## Limits
//!
//! - In-memory only; no I/O, store rows or map type from the caller.
//! - Covers the listed keys and duplicate/referrer cases only.
//!
//! Because: the reducers define fact ordering and referrer counts, so dedup
//! and the declaring-file exclusion are their contract.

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

use Operational::Reduce::{By_Key, Referrers};

#[test]
fn By_Key_Sorts_And_Dedups_By_Key() {
	let Rows = vec![
		("b", "second"),
		("a", "first"),
		("b", "duplicate"),
		("c", "third"),
		("a", "duplicate"),
	];

	let Reduced = By_Key(Rows, |Row| Row.0);

	assert_eq!(Reduced, vec![("a", "first"), ("b", "second"), ("c", "third")]);
}

#[test]
fn By_Key_Is_Deterministic_And_Handles_Empty() {

	let Rows = vec![(2, "two"), (1, "one"), (2, "other")];

	let First = By_Key(Rows.clone(), |Row| Row.0);

	let Second = By_Key(Rows, |Row| Row.0);

	assert_eq!(First, Second);

	assert_eq!(First, vec![(1, "one"), (2, "two")]);

	let Empty:Vec<(i32, &str)> = Vec::new();

	assert!(By_Key(Empty, |Row| Row.0).is_empty());
}

#[test]
fn Referrers_Counts_Distinct_Files_Excluding_Own() {

	let Files = vec![
		"Source/Own.rs",

		"Source/A.rs",

		"Source/A.rs",

		"Source/B.rs",

		"Source/Own.rs",

		"Source/C.rs",
	];

	assert_eq!(Referrers(Files, "Source/Own.rs"), 3);
}

#[test]
fn Referrers_Handles_Empty_And_Own_Only() {

	let Empty:Vec<&str> = Vec::new();

	assert_eq!(Referrers(Empty, "Source/Own.rs"), 0);

	assert_eq!(
		Referrers(vec!["Source/Own.rs", "Source/Own.rs"], "Source/Own.rs"),

		0
	);

	assert_eq!(
		Referrers(vec!["Source/A.rs", "Source/B.rs"], "Source/Own.rs"),

		2
	);
}
