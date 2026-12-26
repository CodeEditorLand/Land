//! # Composite::Test::Round::Seal_Folds_And_Verifies

#[test]
fn Fn() {

	let Text = Seal::Canonical::Fn("one	two\nthree");

	assert_eq!(Text, "one two three");

	let Digest = Seal::Digest_Of::Fn(&Text);

	assert!(Seal::Verify::Fn(&Text, &Digest));

	assert!(!Seal::Verify::Fn("other", &Digest));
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
