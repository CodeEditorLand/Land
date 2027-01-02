//! # Composite::Test::Round::Seal_Folds_And_Verifies: seal folds and verifies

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
