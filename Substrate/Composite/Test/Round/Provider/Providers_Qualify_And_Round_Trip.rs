//! # Composite::Test::Round::Providers_Qualify_And_Round_Trip

#[test]
fn Fn() {

	let Qualification =
		Composite::Material::Provider::Qualification::Struct::New(
			"Notation/Seal",

			"receipt:42",
		);

	Qualification.Check().unwrap();

	assert_eq!(
		Composite::Material::Provider::Qualification::Struct::Parse(
			&Qualification.Text()
		),

		Some(Qualification.clone())
	);

	let Provider = Composite::Material::Provider::Provider::Struct::New(
		"SealProvider",

		"Notation/Seal",

		"Land::Composite::Seal",

		Qualification,
	);

	Provider.Check().unwrap();

	assert!(Provider.Is_Qualified());

	assert_eq!(
		Composite::Material::Provider::Provider::Struct::Parse(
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
