//! # Composite::Test::Round::Native_Traits_Are_Pure: native traits are pure

#[test]
fn Fn() {
	assert_eq!(Fixed_Clock(42).Now(), 42);

	assert_eq!(Empty_Environment.Get("missing"), None);

	assert_eq!(
		Composite::Material::Provider::Value_Provider::ProviderValue_Provider::Provide(
			&Composite::Material::Provider::Empty::ProviderEmpty,

			"missing"
		),

		None
	);

	use Composite::Foundation::Native::{
		Contract::{
			Clock::ContractClock as Clock,
			Environment::ContractEnvironment as Environment,
		},
		Double::{
			Empty_Environment::DoubleEmpty_Environment as Empty_Environment,
			Fixed_Clock::DoubleFixed_Clock as Fixed_Clock,
		},
	};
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
