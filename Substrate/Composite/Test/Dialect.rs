//! # Composite::Test::Dialect: dialect descriptor round-trips and refusals
//!
//! ## Contract
//!
//! - `Dialect::Parse(&<Text>)` MUST reproduce the descriptor and its digest.
//! - `Dialect::Check` MUST refuse a name without a namespace dot, an empty
//!   version or operation list, whitespace and duplicate operations.
//! - `Dialect::Has` MUST answer membership.
//!
//! ## Limits
//!
//! - Covers fixed descriptors only; no registry or store access.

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

use Composite::{Dialect::Dialect, Version::Version};

/// One valid dialect descriptor.
fn Sample() -> Dialect {
	Dialect::New("rest.assembly", "0.1", &["capability", "material"])
}

#[test]
fn Dialect_Text_Round_Trips() {
	let Each = Sample();

	Each.Check().expect("sample checks");

	let Parsed = Dialect::Parse(&Each.Text()).expect("parse");

	assert_eq!(Each, Parsed);

	assert_eq!(Each.Digest(), Parsed.Digest());
}

#[test]
fn Dialect_Check_Refuses_Bad_Descriptors() {
	let mut No_Dot = Sample();

	No_Dot.Name = String::from("rest");

	assert!(No_Dot.Check().is_err(), "name without dot must be refused");

	let mut No_Version = Sample();

	No_Version.Version.clear();

	assert!(No_Version.Check().is_err(), "empty version must be refused");

	let mut No_Operations = Sample();

	No_Operations.Operations.clear();

	assert!(No_Operations.Check().is_err(), "empty operations must be refused");

	let mut Duplicate = Sample();

	Duplicate.Operations.push(String::from("material"));

	assert!(Duplicate.Check().is_err(), "duplicate operations must be refused");

	let mut Whitespace = Sample();

	Whitespace.Operations.push(String::from("bad op"));

	assert!(Whitespace.Check().is_err(), "whitespace must be refused");
}

#[test]
fn Dialect_Has_Names_Its_Operations() {
	let Each = Sample();

	assert!(Each.Has("capability"));

	assert!(Each.Has("material"));

	assert!(!Each.Has("widget"));
}

#[test]
fn Dialect_Compatibility_Matches_Generated_Version_Matrix() {
	let Versions = ["0.1", "0.2", "0.1.0", "0.1.1", "1.0"];

	for Consumer in Versions {
		for Provider in Versions {
			let Left = Dialect::New("rest.assembly", Consumer, &["capability"]);

			let Right =
				Dialect::New("rest.assembly", Provider, &["capability"]);

			assert_eq!(
				Left.Compatible_With(&Right),
				Expected(Consumer, Provider),
				"`{Consumer}` vs `{Provider}`"
			);
		}
	}
}

/// The documented compatibility rule, used as the matrix oracle.
fn Expected(Consumer:&str, Provider:&str) -> bool {
	let Some(Consumer) = Version::Parse(Consumer) else {
		return false;
	};

	let Some(Provider) = Version::Parse(Provider) else {
		return false;
	};

	if Consumer.Major != Provider.Major {
		return false;
	}

	if Consumer.Minor != Provider.Minor {
		return Consumer.Minor < Provider.Minor;
	}

	Consumer.Patch.unwrap_or(0) <= Provider.Patch.unwrap_or(0)
}
