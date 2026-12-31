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
		Coordinate::Coordinate::CoordinateCoordinate as Coordinate,
		Delta::Delta::DeltaDelta as Delta,
		Seal,
	},
	Material::{Assembly::MaterialAssembly as Assembly, Material::MaterialMaterial as Material},
	Structure::Level::Level::LevelLevelEnum as Level,
	Vocabulary::{
		Catalogue::Division::CatalogueDivision as Division,
		Predicate::{
			Compose::Not,
			Contract::Predicate::ContractPredicateTrait as Predicate,
			Match::{Contains, Equals, Prefix},
		},
	},
};
