//! # Composite::Test::Catalogue::Material_Validates_And_Round_Trips: material validates and round trips

#[test]
fn Fn() {
	let M = Material::New::Fn(
		"Seal",
		Division::Notation,
		"Seal",
		"token",
		"digest",
	);

	Material::Check::Fn(&M).expect("valid material");

	assert_eq!(Material::Address::Fn(&M), Some(String::from("Notation/Seal")));

	assert_eq!(Material::Text::Fn(&M), "Seal|Notation|Seal|token|digest");

	assert_eq!(Material::Parse::Fn(&Material::Text::Fn(&M)), Some(M.clone()));

	assert_eq!(
		Material::Digest::Fn(&M),
		Seal::Digest_Of::Fn(&Material::Text::Fn(&M))
	);

	assert_eq!(
		Material::Digest::Fn(
			&Material::Parse::Fn(&Material::Text::Fn(&M)).unwrap()
		),
		Material::Digest::Fn(&M)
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
