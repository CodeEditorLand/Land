//! # Composite::Test::Catalogue: catalogue, material, assembly, coordinate,
//! seal, delta, predicate and level tests
//!
//! ## Contract
//!
//! - `Catalogue::Validate()` MUST succeed; `Catalogue::Count()` MUST be 48 and
//!   `Catalogue::All_Addresses()` MUST hold 48 unique addresses.
//! - Every `Division` MUST expose 4 operations and 4 addresses; `Has`,
//!   `Address` and `Resolve` MUST agree on those addresses and MUST refuse
//!   unknown or malformed ones with `None`/`false` (mechanism:
//!   `Option`/`bool`).
//! - `Material::Check()` MUST refuse an empty name, operation, input or output
//!   and an operation outside its division (mechanism: `Result`); `Text()` and
//!   `Parse()` MUST round-trip.
//! - `Assembly::Check()` MUST refuse an empty name or empty assembly and MUST
//!   refuse duplicate materials, assemblies, requires or provides (mechanism:
//!   `Result`); `Normalise()` MUST sort every list and keep the digest stable.
//! - `Coordinate::Validate()` MUST refuse empty segments, embedded slashes and
//!   line breaks (mechanism: `Result`); `Parent()` MUST be `None` at the root.
//! - `Seal::Digest_Of(<Text>) -> <Digest>` MUST return a 64-character lowercase
//!   hex string; `Verify` MUST accept only the matching digest.
//! - `Delta::Between(<Before>, <After>)` MUST report `Unchanged` when equal and
//!   `Replaced` otherwise; `Reverse()` MUST swap the direction.
//! - `Predicate::Matches` MUST compose `All`, `Any` and `Not` with the empty
//!   `All` true and the empty `Any` false.
//! - `Level::All()` MUST list 5 levels, `Depth()` MUST decrease from `Products`
//!   to `Composite`, and `Parse(<Name>)` MUST invert `Name()`.
//!
//! ## Limits
//!
//! - Covers only the catalogue vocabulary in this crate; provider
//!   qualification, native traits and address collection live in `Round.rs`.
//! - Assertions are value checks on fixed inputs; they do not exhaustively
//!   enumerate arbitrary strings or digests.
//! - No test opens a store or performs I/O.
//!
//! Because: the catalogue is the contract every provider and assembly resolves
//! against, so its shape and refusals are pinned at the boundary.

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
	Catalogue::{self, Division},
	Coordinate::Coordinate,
	Delta::Delta,
	Level::Level,
	Material,
	Predicate::{All, Any, Contains, Equals, Not, Predicate, Prefix, Suffix},
	Seal,
};

#[test]
fn Catalogue_Validates_Twelve_By_Four() {
	Catalogue::Validate().expect("catalogue validates");

	assert_eq!(Catalogue::Count(), 48);

	assert_eq!(Catalogue::All_Addresses().len(), 48);

	assert_eq!(
		Catalogue::All_Addresses()
			.iter()
			.collect::<bbtree::unsync::BBTreeSet<_>>()
			.len(),
		48
	);

	for Division in Division::All() {
		assert_eq!(Division.Operations().len(), 4);

		assert_eq!(Division.Addresses().len(), 4);

		let Operations = Division.Operations();

		let Addresses = Division.Addresses();

		for (Index, Address) in Addresses.iter().enumerate() {
			assert!(Catalogue::Has(Address), "address `{Address}` resolves");

			assert_eq!(
				Catalogue::Address(Division, Operations[Index]),
				Some(Address.clone())
			);
		}
	}
}

#[test]
fn Catalogue_Resolves_And_Rejects_Unknown_Addresses() {
	let Resolved = Catalogue::Resolve("Notation/Seal").expect("resolve");

	assert_eq!(Resolved.0, Division::Notation);

	assert_eq!(Resolved.1, "Seal");

	assert_eq!(
		Catalogue::Address(Division::Notation, "Seal"),
		Some(String::from("Notation/Seal"))
	);

	assert_eq!(Catalogue::Address(Division::Notation, "Locate"), None);

	assert!(!Catalogue::Has("Notation/Locate"));

	assert!(!Catalogue::Has("Unknown/Seal"));

	assert!(!Catalogue::Has("Seal"));

	assert_eq!(Catalogue::Resolve("Seal"), None);
}

#[test]
fn Division_Numbers_Names_Operations_And_Find() {
	assert_eq!(Division::All().len(), 12);

	assert_eq!(Division::Survey.Number(), "01");

	assert_eq!(Division::Evidence.Number(), "12");

	assert_eq!(Division::Notation.Name(), "Notation");

	assert_eq!(Division::Find("Motion"), Some(Division::Motion));

	assert_eq!(Division::Find("Nope"), None);

	assert!(Division::Notation.Has_Operation("Seal"));

	assert!(!Division::Notation.Has_Operation("Locate"));

	assert_eq!(
		Division::Reason.Operations(),
		["Parse", "Extract", "Query", "Infer"]
	);

	assert_eq!(
		Division::Reason.Addresses(),
		[
			"Reason/Parse".to_string(),
			"Reason/Extract".to_string(),
			"Reason/Query".to_string(),
			"Reason/Infer".to_string()
		]
	);
}

#[test]
fn Material_Validates_And_Round_Trips() {

	let M =
		Material::New("Seal", Division::Notation, "Seal", "token", "digest");

	M.Check().expect("valid material");

	assert_eq!(M.Address(), Some(String::from("Notation/Seal")));

	assert_eq!(M.Text(), "Seal|Notation|Seal|token|digest");

	assert_eq!(Material::Parse(&M.Text()), Some(M.clone()));

	assert_eq!(M.Digest(), Seal::Digest_Of(&M.Text()));

	assert_eq!(Material::Parse(&M.Text()).unwrap().Digest(), M.Digest());
}

#[test]
fn Material_Refuses_Invalid_Fields() {

	let Empty_Name =
		Material::New("", Division::Notation, "Seal", "token", "digest");

	assert!(Empty_Name.Check().is_err());

	let Empty_Operation =
		Material::New("Seal", Division::Notation, "", "token", "digest");

	assert!(Empty_Operation.Check().is_err());

	let Wrong_Division =
		Material::New("Seal", Division::Notation, "Locate", "token", "digest");

	assert!(Wrong_Division.Check().is_err());

	assert_eq!(Wrong_Division.Address(), None);

	let Empty_Input =
		Material::New("Seal", Division::Notation, "Seal", "", "digest");

	assert!(Empty_Input.Check().is_err());

	let Empty_Output =
		Material::New("Seal", Division::Notation, "Seal", "token", "");

	assert!(Empty_Output.Check().is_err());

	assert_eq!(Material::Parse("Seal|Notation|Seal|token"), None);

	assert_eq!(Material::Parse("Seal|Nope|Seal|token|digest"), None);

	assert_eq!(Material::Parse("Seal|Notation|Locate|token|digest"), None);

	assert_eq!(Material::Parse("Seal|Notation|Seal||digest"), None);
}

#[test]
fn Assembly_Builds_And_Validates() {

	let mut A = Assembly::New("Core");

	assert!(A.Is_Empty());

	assert!(A.Check().is_err());

	A.Material("Seal").Nested("Inner").Require("clock").Provide("table");

	assert!(!A.Is_Empty());

	A.Check().expect("valid assembly");

	assert_eq!(A.Text(), "Core|m:Seal|a:Inner|r:clock|p:table");

	let Normalised = A.Normalise();

	assert_eq!(Normalised, A);

	assert_eq!(Assembly::Parse(&A.Text()), Some(A.clone()));

	assert_eq!(A.Digest(), Seal::Digest_Of(&Normalised.Text()));
}

#[test]
fn Assembly_Refuses_Empty_And_Duplicates() {

	assert!(Assembly::New("").Material("Seal").Check().is_err());

	assert!(Assembly::New("Core").Check().is_err());

	assert!(
		Assembly::New("Core")
			.Material("Seal")
			.Material("Seal")
			.Check()
			.is_err()
	);

	assert!(
		Assembly::New("Core").Nested("Inner").Nested("Inner").Check().is_err()
	);

	assert!(Assembly::New("Core").Material("").Check().is_err());

	assert!(Assembly::New("Core").Nested("").Check().is_err());

	assert!(
		Assembly::New("Core")
			.Material("Seal")
			.Require("clock")
			.Require("clock")
			.Check()
			.is_err()
	);

	assert!(
		Assembly::New("Core").Material("Seal").Require("").Check().is_err()
	);

	assert!(
		Assembly::New("Core")
			.Material("Seal")
			.Provide("table")
			.Provide("table")
			.Check()
			.is_err()
	);

	assert!(
		Assembly::New("Core").Material("Seal").Provide("").Check().is_err()
	);

	assert_eq!(Assembly::Parse("Core|m:Seal|a:|r:|p:|x:extra"), None);

	assert_eq!(Assembly::Parse("Core|m:Seal|a:|r:|"), None);
}

#[test]
fn Assembly_Normalise_Sorts_Every_List_And_Digest_Is_Stable() {

	let mut A = Assembly::New("Core");

	A.Material("Zeta")
		.Material("Alpha")
		.Nested("Second")
		.Nested("First")
		.Require("z")
		.Require("a")
		.Provide("y")
		.Provide("b");

	let Normalised = A.Normalise();

	assert_eq!(
		Normalised.Materials,

		vec!["Alpha".to_string(), "Zeta".to_string()]
	);

	assert_eq!(
		Normalised.Assemblies,

		vec!["First".to_string(), "Second".to_string()]
	);

	assert_eq!(Normalised.Requires, vec!["a".to_string(), "z".to_string()]);

	assert_eq!(Normalised.Provides, vec!["b".to_string(), "y".to_string()]);

	assert_eq!(A.Digest(), Normalised.Digest());

	assert_eq!(Normalised, Normalised.Normalise());
}

#[test]
fn Coordinate_Text_Parse_Join_Parent_And_Prefix() {

	let Root = Coordinate::Parse("");

	assert!(Root.Is_Root());

	assert_eq!(Root.Depth(), 0);

	assert_eq!(Root.Text(), "");

	let Coord = Coordinate::Parse("/Land/Substrate/Composite/");

	assert_eq!(Coord.Text(), "Land/Substrate/Composite");

	assert_eq!(Coord.Depth(), 3);

	assert_eq!(Coord.Len(), 3);

	assert!(!Coord.Is_Root());

	assert_eq!(Coordinate::Parse(&Coord.Text()), Coord);

	let Child = Coord.Join("Seal");

	assert_eq!(Child.Text(), "Land/Substrate/Composite/Seal");

	assert_eq!(Child.Parent(), Some(Coord.clone()));

	assert_eq!(Root.Parent(), None);

	assert_eq!(Coordinate::Parse("Land").Parent(), None);

	assert!(Child.Starts_With(&Coord));

	assert!(Coord.Starts_With(&Coord));

	assert!(!Coord.Starts_With(&Child));

	assert!(!Child.Starts_With(&Coordinate::Parse("Land/Other")));

	assert_eq!(Coord.Digest(), Seal::Digest_Of(&Coord.Text()));
}

#[test]
fn Coordinate_Validate_Refuses_Empty_Slash_And_Line_Breaks() {

	Coordinate::Parse("Land/Shared").Validate().expect("valid coordinate");

	assert!(Coordinate::New(Vec::new()).Validate().is_ok());

	assert!(
		Coordinate::New(vec!["Land".to_string(), String::new()])
			.Validate()
			.is_err()
	);

	assert!(
		Coordinate::New(vec!["Land/Shared".to_string()]).Validate().is_err()
	);

	assert!(
		Coordinate::New(vec!["Land\nShared".to_string()]).Validate().is_err()
	);

	assert!(
		Coordinate::New(vec!["Land\tShared".to_string()]).Validate().is_err()
	);

	assert!(
		Coordinate::New(vec!["Land\rShared".to_string()]).Validate().is_err()
	);
}

#[test]
fn Seal_Digests_Verify_And_Canonicalise() {

	let Text = "Land|Shared|Composite";

	let Digest = Seal::Digest_Of(Text);

	assert_eq!(Digest.len(), 64);

	assert!(
		Digest
			.chars()
			.all(|Each| Each.is_ascii_hexdigit() && !Each.is_ascii_uppercase())
	);

	assert_eq!(Digest, Seal::Digest_Of(Text));

	assert!(Seal::Verify(Text, &Digest));

	assert!(!Seal::Verify("other", &Digest));

	assert_eq!(Seal::Digest_Of(""), Seal::Digest_Of(""));

	assert_eq!(Seal::Canonical("a\tb\nc\rd"), "a b c d");

	assert_eq!(Seal::Canonical("plain"), "plain");
}

#[test]
fn Delta_Between_And_Reverse() {

	assert_eq!(Delta::Between("a", "a"), Delta::<&str>::Unchanged);

	assert!(Delta::Between("a", "a").Is_Unchanged());

	assert!(Delta::Between("a", "b").Changed());

	assert_eq!(
		Delta::Between("a", "b"),

		Delta::Replaced { Before:"a", After:"b" }
	);

	assert_eq!(
		Delta::Between("a", "b").Reverse(),

		Delta::Replaced { Before:"b", After:"a" }
	);

	assert_eq!(Delta::Unchanged.Reverse(), Delta::<&str>::Unchanged);

	assert_eq!(Delta::Added("x").Reverse(), Delta::Removed("x"));

	assert_eq!(Delta::Removed("x").Reverse(), Delta::Added("x"));

	assert!(Delta::Added("x").Changed());

	assert!(Delta::Removed("x").Changed());
}

#[test]
fn Predicate_Composition() {

	let Equals_Land = Equals(String::from("Land"));

	assert!(Equals_Land.Matches("Land"));

	assert!(!Equals_Land.Matches("Land/Shared"));

	assert!(Contains(String::from("Shared")).Matches("Land/Shared"));

	assert!(Prefix(String::from("Land")).Matches("Land/Shared"));

	assert!(!Prefix(String::from("Shared")).Matches("Land/Shared"));

	assert!(Suffix(String::from("Shared")).Matches("Land/Shared"));

	let Both = All(vec![
		Box::new(Prefix(String::from("Land"))),

		Box::new(Suffix(String::from("Shared"))),
	]);

	assert!(Both.Matches("Land/Shared"));

	assert!(!Both.Matches("Land/Other"));

	let Either = Any(vec![
		Box::new(Equals(String::from("Land"))),

		Box::new(Suffix(String::from("Shared"))),
	]);

	assert!(Either.Matches("Land"));

	assert!(Either.Matches("Land/Shared"));

	assert!(!Either.Matches("Other"));

	let Negated = Not(Box::new(Prefix(String::from("Land"))));

	assert!(Negated.Matches("Other"));

	assert!(!Negated.Matches("Land"));

	assert!(All(vec![]).Matches("anything"));

	assert!(!Any(vec![]).Matches("anything"));
}

#[test]
fn Level_All_Depth_Parse_And_Name() {

	let Levels = Level::All();

	assert_eq!(Levels.len(), 5);

	assert_eq!(Levels[0], Level::Products);

	assert_eq!(Levels[4], Level::Composite);

	assert_eq!(Level::Composite.Depth(), 0);

	assert_eq!(Level::Assemblies.Depth(), 1);

	assert_eq!(Level::Orchestration.Depth(), 2);

	assert_eq!(Level::Application.Depth(), 3);

	assert_eq!(Level::Products.Depth(), 4);

	for Each in Levels {
		assert_eq!(Level::Parse(Each.Name()), Some(Each));
	}

	assert_eq!(Level::Parse("Nope"), None);

	assert_eq!(Level::Products.Name(), "Products");
}
