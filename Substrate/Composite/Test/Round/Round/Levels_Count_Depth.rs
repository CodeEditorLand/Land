//! # Composite::Test::Round::Levels_Count_Depth: levels count depth

#[test]
fn Fn() {
	assert_eq!(Level::Composite.Depth(), 0);

	assert!(Level::Assemblies.Depth() > Level::Composite.Depth());

	assert!(Level::Products.Depth() > Level::Application.Depth());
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
		Catalogue::Division::CatalogueDivision as Division,
		Predicate::{
			Compose::Not,
			Contract::Predicate::ContractPredicateTrait as Predicate,
			Match::{Contains, Equals, Prefix},
		},
	},
};
