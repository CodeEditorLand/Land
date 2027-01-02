//! # Composite::Test::Catalogue::Delta_Between_And_Reverse: delta between reports change, and reverse swaps before and after or added and removed

#[test]
fn Fn() {
	assert_eq!(Delta::Between("a", "a"), Delta::<&str>::Unchanged);

	assert!(Delta::Between("a", "a").Is_Unchanged());

	assert!(Delta::Between("a", "b").Changed());

	assert_eq!(
		Delta::Between("a", "b"),
		Delta::Replaced { Before: "a", After: "b" }
	);

	assert_eq!(
		Delta::Between("a", "b").Reverse(),
		Delta::Replaced { Before: "b", After: "a" }
	);

	assert_eq!(Delta::Unchanged.Reverse(), Delta::<&str>::Unchanged);

	assert_eq!(Delta::Added("x").Reverse(), Delta::Removed("x"));

	assert_eq!(Delta::Removed("x").Reverse(), Delta::Added("x"));

	assert!(Delta::Added("x").Changed());

	assert!(Delta::Removed("x").Changed());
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
