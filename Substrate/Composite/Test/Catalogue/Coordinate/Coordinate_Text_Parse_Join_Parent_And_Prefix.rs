//! # Composite::Test::Catalogue::Coordinate_Text_Parse_Join_Parent_And_Prefix

#[test]
fn Fn() {
	let Root = Coordinate::Parse("");

	assert!(Root.Is_Root());

	assert_eq!(Root.Depth(), 0);

	assert_eq!(Root.Text(), "");

	let Coord = Coordinate::Parse("/Land/Substrate/Composite/");

	assert_eq!(Coord.Text(), "Land/Substrate/Composite");

	assert_eq!(Coord.Depth(), 3);

	assert_eq!(Coord.Len(), 3);

	assert!(!Coord.Is_Root());

	assert_eq!(Coordinate::Parse(&Coord.Text()), Coord);

	let Child = Coord.Join("Seal");

	assert_eq!(Child.Text(), "Land/Substrate/Composite/Seal");

	assert_eq!(Child.Parent(), Some(Coord.clone()));

	assert_eq!(Root.Parent(), None);

	assert_eq!(Coordinate::Parse("Land").Parent(), None);

	assert!(Child.Starts_With(&Coord));

	assert!(Coord.Starts_With(&Coord));

	assert!(!Coord.Starts_With(&Child));

	assert!(!Child.Starts_With(&Coordinate::Parse("Land/Other")));

	assert_eq!(Coord.Digest(), Seal::Digest_Of::Fn(&Coord.Text()));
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
