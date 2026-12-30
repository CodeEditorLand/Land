//! # Composite::Test::Catalogue::Assembly_Normalise_Sorts_Every_List_And_Digest_Is_Stable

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
		Delta::Delta::Enum as Delta,
		Seal,
	},
	Material::{Assembly::Struct as Assembly, Material::Struct as Material},
	Structure::Level::Level::Enum as Level,
	Vocabulary::{
		Catalogue::{self, Division::Enum as Division},
		Predicate::{
			Compose::{All, Any, Not},
			Contract::Predicate::Trait as Predicate,
			Match::{Contains, Equals, Prefix, Suffix},
		},
	},
};
