//! # LibraryStore::Test::DialectFamily: dialect row validation and round-trip
//!
//! ## Contract
//!
//! - `Dialect::Validate` MUST accept a valid `Composite::Dialect` row whose
//!   digest matches its text form and MUST refuse a stale digest, a name
//!   without a namespace dot, an empty operation list and duplicate operations.
//! - `Dialect::Write`/`Read` MUST round-trip rows and their digests.
//!
//! ## Limits
//!
//! - One scratch store and one descriptor only; no Element or Exchange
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

use LibraryStore::Dialect;

mod Support;

use Support::Scratch;

/// One valid dialect row.
fn Row() -> Dialect::Type {
	let Record = Composite::Dialect::Dialect::New(
		"rest.assembly",
		"0.1",
		&["capability", "material"],
	);

	Dialect::From_Dialect(&Record)
}

#[test]
fn A_Valid_Dialect_Is_Accepted_And_Round_Trips() {
	let At = Scratch("dialect-family-round-trip");

	let Each = Row();

	Dialect::Validate(Path::new(""), &Each).expect("valid row");

	Dialect::Write(&At, &[Each.clone()]).expect("write");

	let Read = Dialect::Read(&At).expect("read");

	assert_eq!(Read, vec![Each]);

	let _ = std::fs::remove_file(&At);
}

#[test]
fn A_Stale_Digest_Is_Refused() {
	let mut Each = Row();

	Each.Operations.push(String::from("other"));

	assert!(Dialect::Validate(Path::new(""), &Each).is_err());
}

#[test]
fn A_Bad_Row_Is_Refused() {
	let mut Each = Row();

	Each.Name = String::from("rest");

	assert!(Dialect::Validate(Path::new(""), &Each).is_err());

	let mut Each = Row();

	Each.Operations.clear();

	Each.Digest = Dialect::Digest_For(&Each);

	assert!(Dialect::Validate(Path::new(""), &Each).is_err());

	let mut Each = Row();

	Each.Operations.push(String::from("material"));

	Each.Digest = Dialect::Digest_For(&Each);

	assert!(Dialect::Validate(Path::new(""), &Each).is_err());
}
