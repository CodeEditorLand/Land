//! # Composite::Test::Catalogue::Level_All_Depth_Parse_And_Name: levels list all five, report depth, and parse and name their values

#[test]
fn Fn() {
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

use Composite::{
	Foundation::{
		Coordinate::Coordinate::Struct as Coordinate,
		Delta::Delta::DeltaDelta as Delta,
		Seal,
	},
	Material::{
		Assembly::MaterialAssembly as Assembly,
		Material::Struct as Material,
	},
	Structure::Level::Level::LevelLevelEnum as Level,
	Vocabulary::{
		Catalogue::{self, Division::CatalogueDivision as Division},
		Predicate::{
			Compose::{All, Any, Not},
			Contract::Predicate::ContractPredicateTrait as Predicate,
			Match::{Contains, Equals, Prefix, Suffix},
		},
	},
};
