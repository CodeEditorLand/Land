//! # Composite::Test::Round::Predicates_Compose

#[test]
fn Fn() {

	let Value = "land_cap_window";

	assert!(Equals(Value.to_string()).Matches(Value));

	assert!(Contains("cap_".to_string()).Matches(Value));

	assert!(Prefix("land_".to_string()).Matches(Value));

	assert!(Not(Box::new(Contains("missing".to_string()))).Matches(Value));

	assert!(!Equals("other".to_string()).Matches(Value));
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
			Compose::Not::Struct as Not,
			Contract::Predicate::Trait as Predicate,
			Match::{
				Contains::Struct as Contains,
				Equals::Struct as Equals,
				Prefix::Struct as Prefix,
			},
		},
	},
};
