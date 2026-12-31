//! # Composite::Test::Round::From_Materials_Builds_Declaration

#[test]
fn Fn() {
	let Materials = vec![Material::New(
		"Seal",
		Division::Notation,
		"Seal",
		"token",
		"digest",
	)];

	let A =
		Assembly::From_Materials("Core", &Materials, &["clock"], &["table"]);

	assert_eq!(A.Name, "Core");

	assert_eq!(A.Materials, vec!["Seal".to_string()]);

	assert_eq!(A.Requires, vec!["clock".to_string()]);

	assert_eq!(A.Provides, vec!["table".to_string()]);

	assert!(A.Check().is_ok());

	assert_eq!(Composite::Material::Addresses::Fn(&Materials).len(), 1);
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
		Catalogue::Division::CatalogueDivision as Division,
		Predicate::{
			Compose::Not,
			Contract::Predicate::ContractPredicateTrait as Predicate,
			Match::{Contains, Equals, Prefix},
		},
	},
};
