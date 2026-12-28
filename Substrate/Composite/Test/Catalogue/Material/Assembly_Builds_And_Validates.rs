//! # Composite::Test::Catalogue::Assembly_Builds_And_Validates

#[test]
fn Fn() {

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

	assert_eq!(A.Digest(), Seal::Digest_Of::Fn(&Normalised.Text()));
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
