//! # Composite::Test::Provider: qualification and provider validation tests
//!
//! ## Contract
//!
//! - `Qualification::Check()` MUST accept a known `<Division>/<Operation>` with
//!   non-empty evidence and MUST refuse an unknown division or operation, a
//!   bare division without an operation, and empty evidence (mechanism:
//!   `Result`).
//! - `Qualification::Parse(<Text>)` MUST round-trip `Text()` and preserve the
//!   digest.
//! - `Provider::Check()` MUST refuse a default (unqualified) qualification, a
//!   qualification for a different operation, and an empty implementation
//!   (mechanism: `Result`); `Is_Qualified()` MUST be false for the default.
//! - `Provider::Parse(<Text>)` MUST round-trip `Text()` and preserve the
//!   digest.
//! - `Providers_Qualified(<Slice>) -> Result` MUST accept a list of distinct
//!   qualified providers and MUST refuse duplicates and any unqualified entry.
//!
//! ## Limits
//!
//! - Tests use a handful of fixed division/operation names; arbitrary provider
//!   identifiers are not enumerated.
//! - No store or I/O is exercised.
//!
//! Because: a provider is only admissible when its qualification names the same
//! operation it claims.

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

use Composite::{Provider, Providers_Qualified, Qualification};

#[test]
fn Qualification_Checks_Division_Operation_And_Evidence() {
	let Good = Qualification::New("Archive/Store", "receipt:Archive.Store#1");

	assert!(Good.Check().is_ok());

	assert!(Qualification::New("Archive/Compose", "r").Check().is_err());

	assert!(Qualification::New("Nowhere/Store", "r").Check().is_err());

	assert!(Qualification::New("Archive", "r").Check().is_err());

	assert!(Qualification::New("Archive/Store", "").Check().is_err());

	let Parsed = Qualification::Parse(&Good.Text()).expect("parse");

	assert_eq!(Parsed, Good);

	assert_eq!(Parsed.Digest(), Good.Digest());
}

#[test]
fn Provider_Requires_A_Matching_Qualification() {
	let Good = Provider::New(
		"Archive.Store.Redb",
		"Archive/Store",
		"Shared::Store::Ledger",
		Qualification::New("Archive/Store", "receipt:Archive.Store#1"),
	);

	assert!(Good.Check().is_ok());

	let Parsed = Provider::Parse(&Good.Text()).expect("parse");

	assert_eq!(Parsed, Good);

	assert_eq!(Parsed.Digest(), Good.Digest());

	// An unqualified provider is refused.
	let Unqualified = Provider::New(
		"Archive.Store.Redb",
		"Archive/Store",
		"Shared::Store::Ledger",
		Qualification::default(),
	);

	assert!(!Unqualified.Is_Qualified());

	assert!(Unqualified.Check().is_err());

	// A qualification for another operation is refused.
	let Mismatched = Provider::New(
		"Archive.Store.Redb",
		"Archive/Store",
		"Shared::Store::Ledger",
		Qualification::New("Archive/Index", "receipt:Archive.Index#1"),
	);

	assert!(Mismatched.Check().is_err());

	// An unnamed implementation is refused.
	let Empty = Provider::New(
		"Archive.Store.Redb",
		"Archive/Store",
		"",
		Qualification::New("Archive/Store", "receipt:Archive.Store#1"),
	);

	assert!(Empty.Check().is_err());
}

#[test]
fn Providers_Qualified_Rejects_Duplicates_And_Unqualified() {
	let One = Provider::New(
		"Archive.Store.Redb",
		"Archive/Store",
		"Shared::Store::Ledger",
		Qualification::New("Archive/Store", "receipt:Archive.Store#1"),
	);

	assert!(
		Providers_Qualified(&[
			One.clone(),
			Provider::New(
				"Archive.Store.Memory",
				"Archive/Store",
				"Shared::Store::Memory",
				Qualification::New("Archive/Store", "receipt:Archive.Store#2"),
			)
			.clone()
		])
		.is_ok()
	);

	assert!(Providers_Qualified(&[One.clone(), One.clone()]).is_err());

	assert!(
		Providers_Qualified(&[
			One,

			Provider::New(
				"Archive.Store.Memory",

				"Archive/Store",

				"Shared::Store::Memory",

				Qualification::default(),
			)
		])
		.is_err()
	);
}
