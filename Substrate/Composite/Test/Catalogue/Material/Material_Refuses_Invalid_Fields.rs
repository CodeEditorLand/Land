//! # Composite::Test::Catalogue::Material_Refuses_Invalid_Fields: material refuses invalid fields

#[test]
fn Fn() {
	assert!(
		Material::Check::Fn(&Material::New::Fn(
			"",
			Division::Notation,
			"Seal",
			"token",
			"digest"
		))
		.is_err()
	);

	assert!(
		Material::Check::Fn(&Material::New::Fn(
			"Seal",
			Division::Notation,
			"",
			"token",
			"digest"
		))
		.is_err()
	);

	let Wrong_Division = Material::New::Fn(
		"Seal",
		Division::Notation,
		"Locate",
		"token",
		"digest",
	);

	assert!(Material::Check::Fn(&Wrong_Division).is_err());

	assert_eq!(Material::Address::Fn(&Wrong_Division), None);

	assert!(
		Material::Check::Fn(&Material::New::Fn(
			"Seal",
			Division::Notation,
			"Seal",
			"",
			"digest"
		))
		.is_err()
	);

	assert!(
		Material::Check::Fn(&Material::New::Fn(
			"Seal",
			Division::Notation,
			"Seal",
			"token",
			""
		))
		.is_err()
	);

	assert_eq!(Material::Parse::Fn("Seal|Notation|Seal|token"), None);

	assert_eq!(Material::Parse::Fn("Seal|Nope|Seal|token|digest"), None);

	assert_eq!(Material::Parse::Fn("Seal|Notation|Locate|token|digest"), None);

	assert_eq!(Material::Parse::Fn("Seal|Notation|Seal||digest"), None);

	assert!(
		Material::Check::Fn(&Material::New::Fn(
			"Seal|x",
			Division::Notation,
			"Seal",
			"token",
			"digest"
		))
		.is_err(),
		"pipe in material name must be refused"
	);

	assert!(
		Material::Check::Fn(&Material::New::Fn(
			"Seal",
			Division::Notation,
			"Seal",
			"to|ken",
			"digest"
		))
		.is_err(),
		"pipe in material input must be refused"
	);
}

use Composite::{
	Foundation::{
		Coordinate::Coordinate::Struct as Coordinate,
		Delta::Delta::DeltaDelta as Delta,
		Seal,
	},
	Material::{Assembly::MaterialAssembly as Assembly, Material},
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
