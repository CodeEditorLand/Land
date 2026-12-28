//! # Composite::Test::Catalogue::Division_Numbers_Names_Operations_And_Find

#[test]
fn Fn() {

	assert_eq!(Division::All().len(), 12);

	assert_eq!(Division::Survey.Number(), "01");

	assert_eq!(Division::Evidence.Number(), "12");

	assert_eq!(Division::Notation.Name(), "Notation");

	assert_eq!(Division::Find("Motion"), Some(Division::Motion));

	assert_eq!(Division::Find("Nope"), None);

	assert!(Division::Notation.Has_Operation("Seal"));

	assert!(!Division::Notation.Has_Operation("Locate"));

	assert_eq!(
		Division::Reason.Operations(),

		["Parse", "Extract", "Query", "Infer"]
	);

	assert_eq!(
		Division::Reason.Addresses(),

		[
			"Reason/Parse".to_string(),

			"Reason/Extract".to_string(),

			"Reason/Query".to_string(),

			"Reason/Infer".to_string()
		]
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
		Catalogue::{self, Division::Enum as Division},
		Predicate::{
			Compose::{All, Any, Not},
			Contract::Predicate::Trait as Predicate,
			Match::{Contains, Equals, Prefix, Suffix},
		},
	},
};
