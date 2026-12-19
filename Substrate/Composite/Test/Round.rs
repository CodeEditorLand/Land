//! # Composite::Test::Round: material, assembly and provider round-trips
//!
//! ## Contract
//!
//! - `Material::Parse(&<Text>)` MUST reproduce the material and its digest.
//! - `Assembly::Parse(&<Normalised>)` MUST reproduce the assembly and its
//!   digest; `From_Materials` MUST populate name, materials, requires and
//!   provides and pass `Check()`.
//! - `Qualification::Parse(&<Text>)` and `Provider::Parse(&<Text>)` MUST
//!   round-trip and keep the digest; `Providers_Qualified` MUST refuse a
//!   duplicate provider (mechanism: `Result`).
//! - `Seal::Canonical(<Text>)` MUST collapse tabs and newlines to single
//!   spaces; `Digest_Of` MUST verify only against the same text.
//! - `Coordinate::Parse("/Core/")` MUST strip surrounding slashes, and
//!   `Join(<Segment>)` MUST append one segment.
//! - `Delta::Between` MUST report `Unchanged`/`Changed` and `Reverse()` MUST
//!   invert it; predicates MUST compose.
//! - `Catalogue` MUST resolve all 48 addresses, and `Division::From_Number`
//!   MUST return `Some` for `"03"` and `None` for `"99"` (mechanism: `Option`).
//!
//! ## Limits
//!
//! - Covers only the fixed inputs named in each test; no property-based
//!   enumeration of arbitrary strings or coordinates.
//! - No store, filesystem or network access.
//!
//! Because: text forms are the interchange contract between providers and
//! assemblies, so parse/render symmetry is the subject.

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

use Composite::{
	Assembly,
	Catalogue::Division,
	Coordinate::Coordinate,
	Delta::Delta,
	Level::Level,
	Material,
	Predicate::{Contains, Equals, Not, Predicate, Prefix},
	Seal,
};

#[test]
fn Material_Text_Round_Trips() {
	let M =
		Material::New("Seal", Division::Notation, "Seal", "token", "digest");

	let Parsed = Material::Parse(&M.Text()).expect("parse");

	assert_eq!(M, Parsed);

	assert_eq!(M.Digest(), Parsed.Digest());
}

#[test]
fn Assembly_Text_Round_Trips() {
	let mut A = Assembly::New("Cache");

	A.Material("Seal").Nested("Core").Require("clock").Provide("table");

	let Parsed = Assembly::Parse(&A.Normalise().Text()).expect("parse");

	assert_eq!(A.Normalise(), Parsed);

	assert_eq!(A.Digest(), Parsed.Digest());
}

#[test]
fn Providers_Qualify_And_Round_Trip() {
	let Qualification =
		Composite::Qualification::New("Notation/Seal", "receipt:42");

	Qualification.Check().unwrap();

	assert_eq!(
		Composite::Qualification::Parse(&Qualification.Text()),
		Some(Qualification.clone())
	);

	let Provider = Composite::Provider::New(
		"SealProvider",
		"Notation/Seal",
		"Land::Composite::Seal",
		Qualification,
	);

	Provider.Check().unwrap();

	assert!(Provider.Is_Qualified());

	let Parsed = Composite::Provider::Parse(&Provider.Text()).expect("parse");

	assert_eq!(Parsed, Provider);

	Composite::Providers_Qualified(&[Provider.clone()]).unwrap();

	assert!(
		Composite::Providers_Qualified(&[Provider.clone(), Provider]).is_err()
	);
}

#[test]
fn From_Materials_Builds_Declaration() {
	let Materials = vec![Material::New(
		"Seal",
		Division::Notation,
		"Seal",
		"token",
		"digest",
	)];

	let A =
		Assembly::From_Materials("Core", &Materials, &["clock"], &["table"]);

	assert_eq!(A.Name, "Core");

	assert_eq!(A.Materials, vec!["Seal".to_string()]);

	assert_eq!(A.Requires, vec!["clock".to_string()]);

	assert_eq!(A.Provides, vec!["table".to_string()]);

	assert!(A.Check().is_ok());

	assert_eq!(Composite::Addresses(&Materials).len(), 1);
}

#[test]
fn Native_Traits_Are_Pure() {
	use Composite::Native::{
		Clock,
		Empty_Environment,
		Environment,
		Fixed_Clock,
	};

	assert_eq!(Fixed_Clock(42).Now(), 42);

	assert_eq!(Empty_Environment.Get("missing"), None);

	let Empty = Composite::Empty;

	assert_eq!(Composite::Value_Provider::Provide(&Empty, "missing"), None);
}

#[test]
fn Seal_Folds_And_Verifies() {
	let Text = Seal::Canonical("one	two\nthree");

	assert_eq!(Text, "one two three");

	let Digest = Seal::Digest_Of(&Text);

	assert!(Seal::Verify(&Text, &Digest));

	assert!(!Seal::Verify("other", &Digest));
}

#[test]
fn Coordinate_Parses_And_Joins() {
	let Root = Coordinate::Parse("/Core/");

	assert!(!Root.Is_Root());

	assert_eq!(Root.Text(), "Core");

	assert_eq!(Root.Depth(), 1);

	let Child = Root.Join("Seal");

	assert_eq!(Child.Text(), "Core/Seal");

	assert_eq!(Coordinate::Parse("Core/Seal"), Child);

	assert_eq!(Child.Digest(), Child.Digest());

	assert!(Coordinate::New(Vec::new()).Is_Root());
}

#[test]
fn Delta_Reverses_And_Reports_Change() {
	let Same = Delta::Between(1, 1);

	assert!(Same.Is_Unchanged());

	assert!(!Same.Changed());

	let Changed = Delta::Between(1, 2);

	assert!(Changed.Changed());

	assert_eq!(Changed.Reverse(), Delta::Replaced { Before:2, After:1 });

	assert_eq!(Delta::Added(3).Reverse(), Delta::Removed(3));
}

#[test]
fn Predicates_Compose() {
	let Value = "land_cap_window";

	assert!(Equals(Value.to_string()).Matches(Value));

	assert!(Contains("cap_".to_string()).Matches(Value));

	assert!(Prefix("land_".to_string()).Matches(Value));

	assert!(Not(Box::new(Contains("missing".to_string()))).Matches(Value));

	assert!(!Equals("other".to_string()).Matches(Value));
}

#[test]
fn Catalogue_Resolves_Every_Address() {
	let Addresses = Composite::Catalogue::All_Addresses();

	assert_eq!(Addresses.len(), 48);

	assert_eq!(Composite::Catalogue::Count(), 48);

	for Address in &Addresses {
		assert!(Composite::Catalogue::Has(Address));

		assert!(Composite::Catalogue::Resolve(Address).is_some());
	}

	let Division =
		Composite::Catalogue::Division::Find("Archive").expect("division");

	assert_eq!(Division.Number(), "03");

	assert_eq!(Division.Operations().len(), 4);

	assert_eq!(Division.Addresses().len(), 4);

	assert!(Division.Has_Operation(Division.Operations()[0]));

	assert!(
		Composite::Catalogue::Address(Division, Division.Operations()[0])
			.is_some()
	);

	assert_eq!(
		Composite::Catalogue::Division::From_Number("03"),
		Some(Division)
	);

	assert_eq!(Composite::Catalogue::Division::From_Number("99"), None);
}

#[test]
fn Levels_Count_Depth() {
	assert_eq!(Level::Composite.Depth(), 0);

	assert!(Level::Assemblies.Depth() > Level::Composite.Depth());

	assert!(Level::Products.Depth() > Level::Application.Depth());
}
