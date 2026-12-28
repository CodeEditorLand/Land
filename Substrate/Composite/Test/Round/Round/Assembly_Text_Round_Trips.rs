//! # Composite::Test::Round::Assembly_Text_Round_Trips

#[test]
fn Fn() {

	let mut A = Assembly::New("Cache");

	A.Material("Seal").Nested("Core").Require("clock").Provide("table");

	let Parsed = Assembly::Parse(&A.Normalise().Text()).expect("parse");

	assert_eq!(A.Normalise(), Parsed);

	assert_eq!(A.Digest(), Parsed.Digest());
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
		Catalogue::Division::Enum as Division,
		Predicate::{
			Compose::Not,
			Contract::Predicate::Trait as Predicate,
			Match::{Contains, Equals, Prefix},
		},
	},
};
