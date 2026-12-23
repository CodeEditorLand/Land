//! # LibraryStore::Test::ExportFamily: export row validation and round-trip
//!
//! ## Contract
//!
//! - `Export::Validate` MUST accept a valid `Composite::Export` row whose
//!   digest matches its text form and MUST refuse a stale digest, an empty
//!   operation, an id outside its owner namespace and a duplicate list entry.
//! - `Export::Write`/`Read` MUST round-trip rows and their digests.
//! - `Export::From_Export` MUST compute the digest from the pure declaration.
//!
//! ## Limits
//!
//! - One scratch store and one declaration only; no Element or Exchange
//!   resolution is exercised.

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

use LibraryStore::Export;

mod Support;

use Support::Scratch;

/// One valid export row.
fn Row() -> Export::Type {
	let Record = Composite::Export::Export::New(
		"Rest/transform",
		"Rest",
		"rest.assembly",
		"capability",
		"Composite/Assembly",
		"0.0.1",
		&[],
		&[],
		&["filesystem"],
		&["transform"],
		"Element/Rest/Configuration/Source/Assembly.rs",
	);

	Export::From_Export(&Record)
}

#[test]
fn A_Valid_Export_Is_Accepted_And_Round_Trips() {
	let At = Scratch("export-family-round-trip");

	let Each = Row();

	Export::Validate(Path::new(""), &Each).expect("valid row");

	Export::Write(&At, &[Each.clone()]).expect("write");

	let Read = Export::Read(&At).expect("read");

	assert_eq!(Read, vec![Each]);

	let _ = std::fs::remove_file(&At);
}

#[test]
fn A_Stale_Digest_Is_Refused() {
	let mut Each = Row();

	Each.Provides.push(String::from("other"));

	assert!(Export::Validate(Path::new(""), &Each).is_err());
}

#[test]
fn A_Bad_Row_Is_Refused() {
	let mut Each = Row();

	Each.Operation = String::new();

	assert!(Export::Validate(Path::new(""), &Each).is_err());

	let mut Each = Row();

	Each.ID = String::from("Water/transform");

	assert!(Export::Validate(Path::new(""), &Each).is_err());

	let mut Each = Row();

	Each.Requires.push(String::from("filesystem"));

	Each.Digest = Export::Digest_For(&Each);

	assert!(Export::Validate(Path::new(""), &Each).is_err());
}
