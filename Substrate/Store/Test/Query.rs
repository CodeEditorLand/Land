//! # LibraryStore::Test::Query: the query graph memoises and invalidates
//!
//! ## Contract
//!
//! - A tracked query over an unchanged capture MUST run once; calling it again
//!   with the same input MUST NOT increment the run counter.
//! - Changing the capture input MUST invalidate the query and run it again.
//! - `Artefact::All(<Database>, <Input>)` MUST return artefacts in key order,
//!   and `Artefact::One` MUST find a single element/kind or return `None`.
//! - `Cfg::Fn(<Database>, <Input>)` MUST equal `Emit::Cfg_Flags_From(&[], &[])`
//!   for an empty capture.
//!
//! ## Limits
//!
//! - Memoisation is observed through one `AtomicUsize` counter in a
//!   single-threaded test; concurrent queries are not covered.
//! - The `Cfg` agreement is checked only for empty inputs.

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

use std::sync::atomic::{AtomicUsize, Ordering};

use salsa::Setter;
use LibraryStore::{
	Publish::Published,
	Query::{Artefact, Cfg, Database, Table},
};

static RUNS:AtomicUsize = AtomicUsize::new(0);

#[salsa::tracked]
fn Counted(Database:&dyn Database::DB, Input:Table::Struct) -> usize {
	RUNS.fetch_add(1, Ordering::SeqCst);

	Input.Artefacts(Database).len()
}

fn Row(Element:&str, Kind:&str, Digest:&str) -> Published {
	Published {
		At:format!("Element/{Element}/Target/{Kind}"),

		Digest:Digest.to_string(),

		Element:Element.to_string(),

		Kind:Kind.to_string(),

		Variant:String::new(),
	}
}

#[test]
fn a_second_question_over_the_same_capture_does_not_run_again() {
	RUNS.store(0, Ordering::SeqCst);

	let mut Database = Database::Store::default();

	let Input = Table::Struct::new(
		&Database,
		Vec::new(),
		Vec::new(),
		vec![Row("Rest", "Tree", "aaaa")],
	);

	assert_eq!(*Counted(&Database, Input), 1);

	assert_eq!(RUNS.load(Ordering::SeqCst), 1);

	assert_eq!(*Counted(&Database, Input), 1);

	assert_eq!(
		RUNS.load(Ordering::SeqCst),
		1,
		"a memoised query must not run again"
	);

	// A changed capture is a new input, so the query runs again.
	Input
		.set_Artefacts(&mut Database)
		.to(vec![Row("Rest", "Tree", "aaaa"), Row("Sky", "Pages", "bbbb")]);

	assert_eq!(*Counted(&Database, Input), 2);

	assert_eq!(RUNS.load(Ordering::SeqCst), 2);
}

#[test]
fn artefact_answers_are_key_ordered_and_one_finds_by_element_and_kind() {
	let Database = Database::Store::default();

	let Input = Table::Struct::new(
		&Database,
		Vec::new(),
		Vec::new(),
		vec![Row("Sky", "Pages", "bbbb"), Row("Rest", "Tree", "aaaa")],
	);

	let All = Artefact::All(&Database, Input);

	assert_eq!(All[0].Element, "Rest");

	assert_eq!(All[1].Element, "Sky");

	let One =
		Artefact::One(&Database, Input, "Rest".to_string(), "Tree".to_string());

	assert_eq!(One.as_ref().map(|Each| Each.Digest.as_str()), Some("aaaa"));

	assert!(
		Artefact::One(
			&Database,
			Input,
			"Rest".to_string(),
			"Pages".to_string()
		)
		.is_none()
	);
}

#[test]
fn cfg_query_agrees_with_the_one_implementation() {
	let Database = Database::Store::default();

	let Input =
		Table::Struct::new(&Database, Vec::new(), Vec::new(), Vec::new());

	assert_eq!(
		Cfg::Fn(&Database, Input).as_str(),
		LibraryStore::Emit::Cfg_Flags_From(&[], &[]).as_str()
	);
}
