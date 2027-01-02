//! # Composite::Test::Catalogue::Assembly_Refuses_Empty_And_Duplicates: assembly refuses empty and duplicates

#[test]
fn Fn() {
	assert!(Assembly::New("").Material("Seal").Check().is_err());

	assert!(Assembly::New("Core").Check().is_err());

	assert!(
		Assembly::New("Core")
			.Material("Seal")
			.Material("Seal")
			.Check()
			.is_err()
	);

	assert!(
		Assembly::New("Core").Nested("Inner").Nested("Inner").Check().is_err()
	);

	assert!(Assembly::New("Core").Material("").Check().is_err());

	assert!(Assembly::New("Core").Nested("").Check().is_err());

	assert!(
		Assembly::New("Core")
			.Material("Seal")
			.Require("clock")
			.Require("clock")
			.Check()
			.is_err()
	);

	assert!(
		Assembly::New("Core").Material("Seal").Require("").Check().is_err()
	);

	assert!(
		Assembly::New("Core")
			.Material("Seal")
			.Provide("table")
			.Provide("table")
			.Check()
			.is_err()
	);

	assert!(
		Assembly::New("Core").Material("Seal").Provide("").Check().is_err()
	);

	assert!(
		Assembly::New("Core|x").Material("Seal").Check().is_err(),
		"pipe in assembly name must be refused"
	);

	assert!(
		Assembly::New("Core").Material("Seal,two").Check().is_err(),
		"comma in material name must be refused"
	);

	assert!(
		Assembly::New("Core").Material("Seal").Require("a|b").Check().is_err(),
		"pipe in required key must be refused"
	);

	assert_eq!(Assembly::Parse("Core|m:Seal|a:|r:|p:|x:extra"), None);

	assert_eq!(Assembly::Parse("Core|m:Seal|a:|r:|"), None);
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
		Catalogue::{self, Division::CatalogueDivision as Division},
		Predicate::{
			Compose::{All, Any, Not},
			Contract::Predicate::ContractPredicateTrait as Predicate,
			Match::{Contains, Equals, Prefix, Suffix},
		},
	},
};
