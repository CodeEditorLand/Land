//! # Composite::Test::Export: export declaration round-trips and refusals
//!
//! ## Contract
//!
//! - `Export::Parse(&<Text>)` MUST reproduce the declaration and its digest.
//! - `Export::Check` MUST refuse an empty field, an id outside its owner
//!   namespace, an unknown kind and a duplicate list entry.
//! - `Kinds` MUST name the closed export kinds.
//!
//! ## Limits
//!
//! - Covers fixed declarations only; no store, filesystem or network access.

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

use Composite::Export::{Export, Kinds};

/// One valid export declaration.
fn Sample() -> Export {
	Export::New(
		"Rest/transform",
		"Rest",
		"Capability",
		"Composite/Assembly",
		"0.0.1",
		&[],
		&[],
		&["filesystem"],
		&["transform"],
		"Element/Rest/Configuration/Source/Assembly.rs",
	)
}

#[test]
fn Export_Text_Round_Trips() {
	let Each = Sample();

	Each.Check().expect("sample checks");

	let Parsed = Export::Parse(&Each.Text()).expect("parse");

	assert_eq!(Each, Parsed);

	assert_eq!(Each.Digest(), Parsed.Digest());
}

#[test]
fn Export_Check_Refuses_Bad_Declarations() {
	let mut Empty = Sample();

	Empty.Schema.clear();

	assert!(Empty.Check().is_err(), "empty schema must be refused");

	let mut Wrong = Sample();

	Wrong.ID = String::from("Water/transform");

	assert!(Wrong.Check().is_err(), "id outside owner must be refused");

	let mut Unknown = Sample();

	Unknown.Kind = String::from("Widget");

	assert!(Unknown.Check().is_err(), "unknown kind must be refused");

	let mut Duplicate = Sample();

	Duplicate.Provides.push(String::from("transform"));

	assert!(Duplicate.Check().is_err(), "duplicate provides must be refused");

	assert!(Export::Parse("Rest/transform|Rest|Capability").is_none());
}

#[test]
fn Kinds_Are_Closed_And_Named() {
	for Each in [
		"Material",
		"Capability",
		"Contract",
		"Surface",
		"FactTable",
		"GeneratedTree",
	] {
		assert!(Kinds.contains(&Each), "kind `{Each}` is declared");
	}

	assert!(!Kinds.contains(&"Widget"));
}
