//! # Composite::Test::Round::Coordinate_Parses_And_Joins

#[test]
fn Fn() {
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
