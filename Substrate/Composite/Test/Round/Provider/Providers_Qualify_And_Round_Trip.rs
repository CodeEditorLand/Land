//! # Composite::Test::Round::Providers_Qualify_And_Round_Trip: providers qualify and round trip

#[test]
fn Fn() {
	let Qualification =
		Composite::Material::Provider::Qualification::ProviderQualification::New(
			"Notation/Seal",

			"receipt:42",
		);

	Qualification.Check().unwrap();

	assert_eq!(
		Composite::Material::Provider::Qualification::ProviderQualification::Parse(
			&Qualification.Text()
		),

		Some(Qualification.clone())
	);

	let Provider =
		Composite::Material::Provider::Provider::ProviderProvider::New(
			"SealProvider",
			"Notation/Seal",
			"Land::Composite::Seal",
			Qualification,
		);

	Provider.Check().unwrap();

	assert!(Provider.Is_Qualified());

	assert_eq!(
		Composite::Material::Provider::Provider::ProviderProvider::Parse(
			&Provider.Text()
		)
		.expect("parse"),
		Provider
	);

	Composite::Material::Provider::Providers_Qualified::Fn(&[Provider.clone()])
		.unwrap();

	assert!(
		Composite::Material::Provider::Providers_Qualified::Fn(&[
			Provider.clone(),
			Provider
		])
		.is_err()
	);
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
