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
