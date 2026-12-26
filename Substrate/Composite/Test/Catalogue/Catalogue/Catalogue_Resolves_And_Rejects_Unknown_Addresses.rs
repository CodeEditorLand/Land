//! # Composite::Test::Catalogue::Catalogue_Resolves_And_Rejects_Unknown_Addresses

#[test]
fn Fn() {

	let Resolved =
		Catalogue::Lookup::Resolve::Fn("Notation/Seal").expect("resolve");

	assert_eq!(Resolved.0, Division::Notation);

	assert_eq!(Resolved.1, "Seal");

	assert_eq!(
		Catalogue::Lookup::Address::Fn(Division::Notation, "Seal"),

		Some(String::from("Notation/Seal"))
	);

	assert_eq!(
		Catalogue::Lookup::Address::Fn(Division::Notation, "Locate"),

		None
	);

	assert!(!Catalogue::Lookup::Has::Fn("Notation/Locate"));

	assert!(!Catalogue::Lookup::Has::Fn("Unknown/Seal"));

	assert!(!Catalogue::Lookup::Has::Fn("Seal"));

	assert_eq!(Catalogue::Lookup::Resolve::Fn("Seal"), None);
}

use Composite::{
	Foundation::{
		Coordinate::Coordinate::Struct as Coordinate,
		Delta::Delta::Enum as Delta,
		Seal,
	},
	Material::{Assembly::Struct as Assembly, Material::Struct as Material},
	Structure::Level::Level::Enum as Level,
	Vocabulary::{
		Catalogue::{self, Division::Enum as Division},
		Predicate::{
			Compose::{All, Any, Not},
			Contract::Predicate::Trait as Predicate,
			Match::{Contains, Equals, Prefix, Suffix},
		},
	},
};
