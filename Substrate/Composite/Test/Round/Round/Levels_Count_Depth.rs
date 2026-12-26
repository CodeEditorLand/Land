//! # Composite::Test::Round::Levels_Count_Depth

#[test]
fn Fn() {

	assert_eq!(Level::Composite.Depth(), 0);

	assert!(Level::Assemblies.Depth() > Level::Composite.Depth());

	assert!(Level::Products.Depth() > Level::Application.Depth());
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
