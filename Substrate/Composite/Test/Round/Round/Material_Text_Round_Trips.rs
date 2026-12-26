//! # Composite::Test::Round::Material_Text_Round_Trips

#[test]
fn Fn() {

	let M =
		Material::New("Seal", Division::Notation, "Seal", "token", "digest");

	let Parsed = Material::Parse(&M.Text()).expect("parse");

	assert_eq!(M, Parsed);

	assert_eq!(M.Digest(), Parsed.Digest());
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
