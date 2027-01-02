//! # Composite::Test::Catalogue::Seal_Digests_Verify_And_Canonicalise: seal digests verify and canonicalise

#[test]
fn Fn() {
	let Text = "Land|Shared|Composite";

	let Digest = Seal::Digest_Of::Fn(Text);

	assert_eq!(Digest.len(), 64);

	assert!(
		Digest
			.chars()
			.all(|Each| Each.is_ascii_hexdigit() && !Each.is_ascii_uppercase())
	);

	assert_eq!(Digest, Seal::Digest_Of::Fn(Text));

	assert!(Seal::Verify::Fn(Text, &Digest));

	assert!(!Seal::Verify::Fn("other", &Digest));

	assert_eq!(Seal::Digest_Of::Fn(""), Seal::Digest_Of::Fn(""));

	assert_eq!(Seal::Canonical::Fn("a\tb\nc\rd"), "a b c d");

	assert_eq!(Seal::Canonical::Fn("plain"), "plain");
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
