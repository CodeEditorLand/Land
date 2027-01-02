//! # Composite::Test::Round::Coordinate_Parses_And_Joins: coordinate parses and joins

#[test]
fn Fn() {
	let Root = Coordinate::Parse::Fn("/Core/");

	assert!(!Coordinate::Is_Root::Fn(&Root));

	assert_eq!(Coordinate::Text::Fn(&Root), "Core");

	assert_eq!(Coordinate::Depth::Fn(&Root), 1);

	let Child = Coordinate::Join::Fn(&Root, "Seal");

	assert_eq!(Coordinate::Text::Fn(&Child), "Core/Seal");

	assert_eq!(Coordinate::Parse::Fn("Core/Seal"), Child);

	assert_eq!(Coordinate::Digest::Fn(&Child), Coordinate::Digest::Fn(&Child));

	assert!(Coordinate::Is_Root::Fn(&Coordinate::New::Fn(Vec::new())));
}

use Composite::{
	Foundation::{
		Coordinate::Coordinate,
		Delta::Delta::DeltaDelta as Delta,
		Seal,
	},
	Material::{
		Assembly::MaterialAssembly as Assembly,
		Material::Struct as Material,
	},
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
