//! # Composite::Test::Catalogue::Material_Refuses_Invalid_Fields

#[test]
fn Fn() {
	assert!(
		Material::New("", Division::Notation, "Seal", "token", "digest")
			.Check()
			.is_err()
	);

	assert!(
		Material::New("Seal", Division::Notation, "", "token", "digest")
			.Check()
			.is_err()
	);

	let Wrong_Division =
		Material::New("Seal", Division::Notation, "Locate", "token", "digest");

	assert!(Wrong_Division.Check().is_err());

	assert_eq!(Wrong_Division.Address(), None);

	assert!(
		Material::New("Seal", Division::Notation, "Seal", "", "digest")
			.Check()
			.is_err()
	);

	assert!(
		Material::New("Seal", Division::Notation, "Seal", "token", "")
			.Check()
			.is_err()
	);

	assert_eq!(Material::Parse("Seal|Notation|Seal|token"), None);

	assert_eq!(Material::Parse("Seal|Nope|Seal|token|digest"), None);

	assert_eq!(Material::Parse("Seal|Notation|Locate|token|digest"), None);

	assert_eq!(Material::Parse("Seal|Notation|Seal||digest"), None);

	assert!(
		Material::New("Seal|x", Division::Notation, "Seal", "token", "digest")
			.Check()
			.is_err(),
		"pipe in material name must be refused"
	);

	assert!(
		Material::New("Seal", Division::Notation, "Seal", "to|ken", "digest")
			.Check()
			.is_err(),
		"pipe in material input must be refused"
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
