//! # Composite::Test::Round::Predicates_Compose: predicates compose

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
			Compose::Not::ComposeNot as Not,
			Contract::Predicate::ContractPredicateTrait as Predicate,
			Match::{
				Contains::MatchContains as Contains,
				Equals::MatchEquals as Equals,
				Prefix::MatchPrefix as Prefix,
			},
		},
	},
};
