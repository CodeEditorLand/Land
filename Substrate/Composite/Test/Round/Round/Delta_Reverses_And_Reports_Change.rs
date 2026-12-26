//! # Composite::Test::Round::Delta_Reverses_And_Reports_Change

#[test]
fn Fn() {

	let Same = Delta::Between(1, 1);

	assert!(Same.Is_Unchanged());

	assert!(!Same.Changed());

	let Changed = Delta::Between(1, 2);

	assert!(Changed.Changed());

	assert_eq!(Changed.Reverse(), Delta::Replaced { Before:2, After:1 });

	assert_eq!(Delta::Added(3).Reverse(), Delta::Removed(3));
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
