//! # Composite::Test::Catalogue::Predicate_Composition: predicates match by equals, contains, prefix and suffix and compose with all, any and not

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
			Compose::{
				All::ComposeAll as All,
				Any::ComposeAny as Any,
				Not::ComposeNot as Not,
			},
			Contract::Predicate::ContractPredicateTrait as Predicate,
			Match::{
				Contains::MatchContains as Contains,
				Equals::MatchEquals as Equals,
				Prefix::MatchPrefix as Prefix,
				Suffix::MatchSuffix as Suffix,
			},
		},
	},
};
