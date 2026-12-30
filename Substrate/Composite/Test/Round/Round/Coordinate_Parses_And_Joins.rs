//! # Composite::Test::Round::Coordinate_Parses_And_Joins

#[test]
fn Fn() {

	let Root = Coordinate::Parse("/Core/");

	assert!(!Root.Is_Root());

	assert_eq!(Root.Text(), "Core");

	assert_eq!(Root.Depth(), 1);

	let Child = Root.Join("Seal");

	assert_eq!(Child.Text(), "Core/Seal");

	assert_eq!(Coordinate::Parse("Core/Seal"), Child);

	assert_eq!(Child.Digest(), Child.Digest());

	assert!(Coordinate::New(Vec::new()).Is_Root());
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
