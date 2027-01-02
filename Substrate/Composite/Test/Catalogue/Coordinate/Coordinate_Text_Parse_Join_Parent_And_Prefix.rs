//! # Composite::Test::Catalogue::Coordinate_Text_Parse_Join_Parent_And_Prefix: coordinate text parses and joins, with parent and prefix checks

#[test]
fn Fn() {
	let Root = Coordinate::Parse::Fn("");

	assert!(Coordinate::Is_Root::Fn(&Root));

	assert_eq!(Coordinate::Depth::Fn(&Root), 0);

	assert_eq!(Coordinate::Text::Fn(&Root), "");

	let Coord = Coordinate::Parse::Fn("/Land/Substrate/Composite/");

	assert_eq!(Coordinate::Text::Fn(&Coord), "Land/Substrate/Composite");

	assert_eq!(Coordinate::Depth::Fn(&Coord), 3);

	assert_eq!(Coordinate::Len::Fn(&Coord), 3);

	assert!(!Coordinate::Is_Root::Fn(&Coord));

	assert_eq!(Coordinate::Parse::Fn(&Coordinate::Text::Fn(&Coord)), Coord);

	let Child = Coordinate::Join::Fn(&Coord, "Seal");

	assert_eq!(Coordinate::Text::Fn(&Child), "Land/Substrate/Composite/Seal");

	assert_eq!(Coordinate::Parent::Fn(&Child), Some(Coord.clone()));

	assert_eq!(Coordinate::Parent::Fn(&Root), None);

	assert_eq!(Coordinate::Parent::Fn(&Coordinate::Parse::Fn("Land")), None);

	assert!(Coordinate::Starts_With::Fn(&Child, &Coord));

	assert!(Coordinate::Starts_With::Fn(&Coord, &Coord));

	assert!(!Coordinate::Starts_With::Fn(&Coord, &Child));

	assert!(!Coordinate::Starts_With::Fn(
		&Child,
		&Coordinate::Parse::Fn("Land/Other")
	));

	assert_eq!(
		Coordinate::Digest::Fn(&Coord),
		Seal::Digest_Of::Fn(&Coordinate::Text::Fn(&Coord))
	);
}

use Composite::{
	Foundation::{
		Coordinate::Coordinate,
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
