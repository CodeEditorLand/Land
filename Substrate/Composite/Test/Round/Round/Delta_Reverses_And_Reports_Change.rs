//! # Composite::Test::Round::Delta_Reverses_And_Reports_Change: delta reverses and reports change

#[test]
fn Fn() {
	let Same = Delta::Between(1, 1);

	assert!(Same.Is_Unchanged());

	assert!(!Same.Changed());

	let Changed = Delta::Between(1, 2);

	assert!(Changed.Changed());

	assert_eq!(Changed.Reverse(), Delta::Replaced { Before: 2, After: 1 });

	assert_eq!(Delta::Added(3).Reverse(), Delta::Removed(3));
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
