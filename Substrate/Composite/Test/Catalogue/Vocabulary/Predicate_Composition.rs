//! # Composite::Test::Catalogue::Predicate_Composition

#[test]
fn Fn() {

	let Equals_Land = Equals(String::from("Land"));

	assert!(Equals_Land.Matches("Land"));

	assert!(!Equals_Land.Matches("Land/Shared"));

	assert!(Contains(String::from("Shared")).Matches("Land/Shared"));

	assert!(Prefix(String::from("Land")).Matches("Land/Shared"));

	assert!(!Prefix(String::from("Shared")).Matches("Land/Shared"));

	assert!(Suffix(String::from("Shared")).Matches("Land/Shared"));

	let Both = All(vec![
		Box::new(Prefix(String::from("Land"))),

		Box::new(Suffix(String::from("Shared"))),
	]);

	assert!(Both.Matches("Land/Shared"));

	assert!(!Both.Matches("Land/Other"));

	let Either = Any(vec![
		Box::new(Equals(String::from("Land"))),

		Box::new(Suffix(String::from("Shared"))),
	]);

	assert!(Either.Matches("Land"));

	assert!(Either.Matches("Land/Shared"));

	assert!(!Either.Matches("Other"));

	let Negated = Not(Box::new(Prefix(String::from("Land"))));

	assert!(Negated.Matches("Other"));

	assert!(!Negated.Matches("Land"));

	assert!(All(vec![]).Matches("anything"));

	assert!(!Any(vec![]).Matches("anything"));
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
			Compose::{
				All::Struct as All,
				Any::Struct as Any,
				Not::Struct as Not,
			},
			Contract::Predicate::Trait as Predicate,
			Match::{
				Contains::Struct as Contains,
				Equals::Struct as Equals,
				Prefix::Struct as Prefix,
				Suffix::Struct as Suffix,
			},
		},
	},
};
