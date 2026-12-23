//! # LibraryStore::Test::RecurseFamily: Proposal and Reading rows round-trip
//!
//! ## Contract
//!
//! - `Proposal::From_Proposal` MUST validate, round-trip through
//!   `Proposal::Write`/`Read`, and refuse a stale digest or unknown status.
//! - `Reading::New` MUST validate, round-trip through `Reading::Write`/`Read`,
//!   and refuse a stale digest or mismatched proposal header.
//!
//! ## Limits
//!
//! - One scratch store and fixed fixtures; no Recurse scan or decision
//!   lifecycle is exercised.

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

use LibraryStore::{Proposal, Reading};

mod Support;

use Support::Scratch;

/// One valid proposal row.
fn Proposal_Row() -> Proposal::Type {
	let Record = Composite::Proposal::Proposal::New(
		"proposal.test",
		"Test proposal",
		"Test intent",
		"Test",
		vec![],
		vec![],
		vec![],
		vec![],
	)
	.expect("proposal");

	Proposal::From_Proposal(&Record)
}

/// One valid reading row.
fn Reading_Row() -> Reading::Type {
	Reading::New(
		"proposal.test",
		"mlir-guard",
		"Proposal|proposal.test\nPlacement|mlir-guard\nChecks|0",
	)
}

#[test]
fn Proposal_Round_Trips_And_Refuses_Bad_Rows() {
	let At = Scratch("recurse-proposal-round-trip");

	let Each = Proposal_Row();

	Proposal::Validate(Path::new(""), &Each).expect("valid proposal row");

	Proposal::Write(&At, &[Each.clone()]).expect("write");

	assert_eq!(Proposal::Read(&At).expect("read"), vec![Each.clone()]);

	let mut Stale = Each.clone();

	Stale.Digest = String::from("stale");

	assert!(Proposal::Validate(Path::new(""), &Stale).is_err());

	let mut Status = Each;

	Status.Status = String::from("Unknown");

	assert!(Proposal::Validate(Path::new(""), &Status).is_err());

	let _ = std::fs::remove_file(&At);
}

#[test]
fn Reading_Round_Trips_And_Refuses_Bad_Rows() {
	let At = Scratch("recurse-reading-round-trip");

	let Each = Reading_Row();

	Reading::Validate(Path::new(""), &Each).expect("valid reading row");

	Reading::Write(&At, &[Each.clone()]).expect("write");

	assert_eq!(Reading::Read(&At).expect("read"), vec![Each.clone()]);

	let mut Stale = Each.clone();

	Stale.Digest = String::from("stale");

	assert!(Reading::Validate(Path::new(""), &Stale).is_err());

	let mut Header = Each;

	Header.Text = String::from("Proposal|other\nPlacement|mlir-guard");

	assert!(Reading::Validate(Path::new(""), &Header).is_err());

	let _ = std::fs::remove_file(&At);
}
