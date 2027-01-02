//! # Composite::Test::Round::Material_Text_Round_Trips: material text round trips

#[test]
fn Fn() {
	let M = Material::New::Fn(
		"Seal",
		Division::Notation,
		"Seal",
		"token",
		"digest",
	);

	let Parsed = Material::Parse::Fn(&Material::Text::Fn(&M)).expect("parse");

	assert_eq!(M, Parsed);

	assert_eq!(Material::Digest::Fn(&M), Material::Digest::Fn(&Parsed));
}

use Composite::{
	Foundation::{
		Coordinate::Coordinate::Struct as Coordinate,
		Delta::Delta::DeltaDelta as Delta,
		Seal,
	},
	Material::{Assembly::MaterialAssembly as Assembly, Material},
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
