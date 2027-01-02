//! # Composite::Test::Catalogue::Assembly_Normalise_Sorts_Every_List_And_Digest_Is_Stable: assembly normalise sorts every list and digest is stable

#[test]
fn Fn() {
	let mut A = Assembly::New("Core");

	A.Material("Zeta")
		.Material("Alpha")
		.Nested("Second")
		.Nested("First")
		.Require("z")
		.Require("a")
		.Provide("y")
		.Provide("b");

	let Normalised = A.Normalise();

	assert_eq!(
		Normalised.Materials,
		vec!["Alpha".to_string(), "Zeta".to_string()]
	);

	assert_eq!(
		Normalised.Assemblies,
		vec!["First".to_string(), "Second".to_string()]
	);

	assert_eq!(Normalised.Requires, vec!["a".to_string(), "z".to_string()]);

	assert_eq!(Normalised.Provides, vec!["b".to_string(), "y".to_string()]);

	assert_eq!(A.Digest(), Normalised.Digest());

	assert_eq!(Normalised, Normalised.Normalise());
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
