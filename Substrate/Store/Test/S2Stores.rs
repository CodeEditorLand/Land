//! S2 shape, invocation, sequence, flow and link: validation, the cell-key
//! checks and the store round-trip.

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

use Store::{S2Flow, S2Invocation, S2Link, S2Sequence, S2Shape};

mod Support;

use Support::Scratch;

#[test]
fn The_Default_S2_Rows_Validate() {
	for Each in &S2Shape::Defaults() {
		assert!(
			S2Shape::Validate(Path::new(""), Each).is_ok(),
			"shape `{}` validates",
			Each.Id
		);
	}

	for Each in &S2Invocation::Defaults() {
		assert!(S2Invocation::Validate(Path::new(""), Each).is_ok());
	}

	for Each in &S2Sequence::Defaults() {
		assert!(S2Sequence::Validate(Path::new(""), Each).is_ok());
	}

	for Each in &S2Flow::Defaults() {
		assert!(S2Flow::Validate(Path::new(""), Each).is_ok());
	}

	for Each in &S2Link::Defaults() {
		assert!(S2Link::Validate(Path::new(""), Each).is_ok());
	}
}

#[test]
fn S2Shape_Refuses_Bad_Kind_Cell_And_Digest() {
	let mut Each = S2Shape::Defaults().remove(0);

	Each.Kind = String::from("Macro");

	Each.Digest = S2Shape::Digest_For(&Each);

	assert!(S2Shape::Validate(Path::new(""), &Each).is_err());

	let mut Each = S2Shape::Defaults().remove(0);

	Each.Region = String::from("not-a-cell");

	Each.Digest = S2Shape::Digest_For(&Each);

	assert!(S2Shape::Validate(Path::new(""), &Each).is_err());

	let mut Each = S2Shape::Defaults().remove(0);

	Each.Path = String::from("1000000000000000>zz");

	Each.Digest = S2Shape::Digest_For(&Each);

	assert!(S2Shape::Validate(Path::new(""), &Each).is_err());

	let mut Each = S2Shape::Defaults().remove(0);

	Each.Digest = String::from("0000");

	assert!(S2Shape::Validate(Path::new(""), &Each).is_err());
}

#[test]
fn S2Invocation_Sequence_Flow_Link_Refuse_Bad_Rows() {
	let mut Each = S2Invocation::Defaults().remove(0);

	Each.Shape.clear();

	assert!(S2Invocation::Validate(Path::new(""), &Each).is_err());

	let mut Each = S2Sequence::Defaults().remove(0);

	Each.Path = String::from("1000000000000000>zz");

	Each.Digest = S2Sequence::Digest_For(&Each);

	assert!(S2Sequence::Validate(Path::new(""), &Each).is_err());

	let mut Each = S2Flow::Defaults().remove(0);

	Each.Element.clear();

	assert!(S2Flow::Validate(Path::new(""), &Each).is_err());

	let mut Each = S2Link::Defaults().remove(0);

	Each.Kind = String::from("Snippet");

	Each.Digest = S2Link::Digest_For(&Each);

	assert!(S2Link::Validate(Path::new(""), &Each).is_err());

	let mut Each = S2Link::Defaults().remove(0);

	Each.Digest = String::from("0000");

	assert!(S2Link::Validate(Path::new(""), &Each).is_err());
}

#[test]
fn The_S2_Families_Round_Trip_Through_The_Store() {
	let At = Scratch("s2-stores");

	S2Shape::Write(&At, &S2Shape::Defaults()).expect("writes shapes");

	S2Invocation::Write(&At, &S2Invocation::Defaults())
		.expect("writes invocations");

	S2Sequence::Write(&At, &S2Sequence::Defaults()).expect("writes sequences");

	S2Flow::Write(&At, &S2Flow::Defaults()).expect("writes flows");

	S2Link::Write(&At, &S2Link::Defaults()).expect("writes links");

	assert_eq!(S2Shape::Read(&At).expect("reads shapes").len(), 1);

	assert_eq!(S2Invocation::Read(&At).expect("reads invocations").len(), 1);

	assert_eq!(S2Sequence::Read(&At).expect("reads sequences").len(), 1);

	assert_eq!(S2Flow::Read(&At).expect("reads flows").len(), 1);

	assert_eq!(S2Link::Read(&At).expect("reads links").len(), 1);

	let _ = std::fs::remove_file(&At);
}
