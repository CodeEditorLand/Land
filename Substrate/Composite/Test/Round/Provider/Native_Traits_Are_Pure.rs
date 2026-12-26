//! # Composite::Test::Round::Native_Traits_Are_Pure

#[test]
fn Fn() {

	assert_eq!(Fixed_Clock(42).Now(), 42);

	assert_eq!(Empty_Environment.Get("missing"), None);

	assert_eq!(
		Composite::Material::Provider::Value_Provider::Trait::Provide(
			&Composite::Material::Provider::Empty::Struct,

			"missing"
		),

		None
	);

	use Composite::Foundation::Native::{
		Contract::{Clock::Trait as Clock, Environment::Trait as Environment},
		Double::{
			Empty_Environment::Struct as Empty_Environment,
			Fixed_Clock::Struct as Fixed_Clock,
		},
	};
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
