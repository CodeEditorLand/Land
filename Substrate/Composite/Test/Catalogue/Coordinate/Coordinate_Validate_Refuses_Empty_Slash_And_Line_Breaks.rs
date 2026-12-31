//! # Composite::Test::Catalogue::Coordinate_Validate_Refuses_Empty_Slash_And_Line_Breaks

#[test]
fn Fn() {
	Coordinate::Parse("Land/Shared").Validate().expect("valid coordinate");

	assert!(Coordinate::New(Vec::new()).Validate().is_ok());

	assert!(
		Coordinate::New(vec!["Land".to_string(), String::new()])
			.Validate()
			.is_err()
	);

	assert!(
		Coordinate::New(vec!["Land/Shared".to_string()]).Validate().is_err()
	);

	assert!(
		Coordinate::New(vec!["Land\nShared".to_string()]).Validate().is_err()
	);

	assert!(
		Coordinate::New(vec!["Land\tShared".to_string()]).Validate().is_err()
	);

	assert!(
		Coordinate::New(vec!["Land\rShared".to_string()]).Validate().is_err()
	);
}

use Composite::{
	Foundation::{
		Coordinate::Coordinate::CoordinateCoordinate as Coordinate,
		Delta::Delta::DeltaDelta as Delta,
		Seal,
	},
	Material::{Assembly::MaterialAssembly as Assembly, Material::MaterialMaterial as Material},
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
