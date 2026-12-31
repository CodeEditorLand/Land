//! # Composite::Test::Catalogue::Material_Validates_And_Round_Trips

#[test]
fn Fn() {
	let M =
		Material::New("Seal", Division::Notation, "Seal", "token", "digest");

	M.Check().expect("valid material");

	assert_eq!(M.Address(), Some(String::from("Notation/Seal")));

	assert_eq!(M.Text(), "Seal|Notation|Seal|token|digest");

	assert_eq!(Material::Parse(&M.Text()), Some(M.clone()));

	assert_eq!(M.Digest(), Seal::Digest_Of::Fn(&M.Text()));

	assert_eq!(Material::Parse(&M.Text()).unwrap().Digest(), M.Digest());
}

use Composite::{
	Foundation::{
		Coordinate::Coordinate::CoordinateCoordinate as Coordinate,
		Delta::Delta::DeltaDelta as Delta,
		Seal,
	},
	Material::{Assembly::MaterialAssembly as Assembly, Material::MaterialMaterial as Material},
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
