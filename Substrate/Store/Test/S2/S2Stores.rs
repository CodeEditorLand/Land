//! # LibraryStore::Test::S2Stores: validation, cell-key checks and store round-trip for the S2 families
//!
//! ## Contract
//!
//! - The default rows of `S2Shape`, `S2Invocation`, `S2Sequence`, `S2Flow` and
//!   `S2Link` MUST each pass their `Validate`.
//! - `S2::Shape::Validate` MUST refuse an unknown kind, an invalid `Region`
//!   cell, an invalid `Path` cell or a stale digest (mechanism: `Result`).
//! - `S2::Invocation::Validate` MUST refuse an empty `Shape`;
//!   `S2::Sequence::Validate` an invalid path cell; `S2::Flow::Validate` an
//!   empty `Element`; `S2::Link::Validate` an unknown kind or stale digest
//!   (mechanism: `Result`).
//! - `Write`/`Read` for each of the five families MUST round-trip the defaults.
//!
//! ## Limits
//!
//! - Only defaults and single-field mutations are exercised; cross-family
//!   references are checked in `S2Gate`, not here.
//! - One row per family is round-tripped.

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

use std::path::Path;

use LibraryStore::S2;

#[path = "../Support.rs"]
mod Support;

use Support::Scratch;

#[test]
fn The_Default_S2_Rows_Validate() {
	for Each in &S2::Shape::Defaults() {
		assert!(
			S2::Shape::Validate(Path::new(""), Each).is_ok(),
			"shape `{}` validates",
			Each.ID
		);
	}

	for Each in &S2::Invocation::Defaults() {
		assert!(S2::Invocation::Validate(Path::new(""), Each).is_ok());
	}

	for Each in &S2::Sequence::Defaults() {
		assert!(S2::Sequence::Validate(Path::new(""), Each).is_ok());
	}

	for Each in &S2::Flow::Defaults() {
		assert!(S2::Flow::Validate(Path::new(""), Each).is_ok());
	}

	for Each in &S2::Link::Defaults() {
		assert!(S2::Link::Validate(Path::new(""), Each).is_ok());
	}
}

#[test]
fn S2Shape_Refuses_Bad_Kind_Cell_And_Digest() {
	let mut Each = S2::Shape::Defaults().remove(0);

	Each.Kind = String::from("Macro");

	Each.Digest = S2::Shape::Digest_For(&Each);

	assert!(S2::Shape::Validate(Path::new(""), &Each).is_err());

	let mut Each = S2::Shape::Defaults().remove(0);

	Each.Region = String::from("not-a-cell");

	Each.Digest = S2::Shape::Digest_For(&Each);

	assert!(S2::Shape::Validate(Path::new(""), &Each).is_err());

	let mut Each = S2::Shape::Defaults().remove(0);

	Each.Path = String::from("1000000000000000>zz");

	Each.Digest = S2::Shape::Digest_For(&Each);

	assert!(S2::Shape::Validate(Path::new(""), &Each).is_err());

	let mut Each = S2::Shape::Defaults().remove(0);

	Each.Digest = String::from("0000");

	assert!(S2::Shape::Validate(Path::new(""), &Each).is_err());
}

#[test]
fn S2Invocation_Sequence_Flow_Link_Refuse_Bad_Rows() {
	let mut Each = S2::Invocation::Defaults().remove(0);

	Each.Shape.clear();

	assert!(S2::Invocation::Validate(Path::new(""), &Each).is_err());

	let mut Each = S2::Sequence::Defaults().remove(0);

	Each.Path = String::from("1000000000000000>zz");

	Each.Digest = S2::Sequence::Digest_For(&Each);

	assert!(S2::Sequence::Validate(Path::new(""), &Each).is_err());

	let mut Each = S2::Flow::Defaults().remove(0);

	Each.Element.clear();

	assert!(S2::Flow::Validate(Path::new(""), &Each).is_err());

	let mut Each = S2::Link::Defaults().remove(0);

	Each.Kind = String::from("Snippet");

	Each.Digest = S2::Link::Digest_For(&Each);

	assert!(S2::Link::Validate(Path::new(""), &Each).is_err());

	let mut Each = S2::Link::Defaults().remove(0);

	Each.Digest = String::from("0000");

	assert!(S2::Link::Validate(Path::new(""), &Each).is_err());
}

#[test]
fn The_S2_Families_Round_Trip_Through_The_Store() {
	let At = Scratch("s2-stores");

	S2::Shape::Write(&At, &S2::Shape::Defaults()).expect("writes shapes");

	S2::Invocation::Write(&At, &S2::Invocation::Defaults())
		.expect("writes invocations");

	S2::Sequence::Write(&At, &S2::Sequence::Defaults())
		.expect("writes sequences");

	S2::Flow::Write(&At, &S2::Flow::Defaults()).expect("writes flows");

	S2::Link::Write(&At, &S2::Link::Defaults()).expect("writes links");

	assert_eq!(S2::Shape::Read(&At).expect("reads shapes").len(), 1);

	assert_eq!(S2::Invocation::Read(&At).expect("reads invocations").len(), 1);

	assert_eq!(S2::Sequence::Read(&At).expect("reads sequences").len(), 1);

	assert_eq!(S2::Flow::Read(&At).expect("reads flows").len(), 1);

	assert_eq!(S2::Link::Read(&At).expect("reads links").len(), 1);

	let _ = std::fs::remove_file(&At);
}
