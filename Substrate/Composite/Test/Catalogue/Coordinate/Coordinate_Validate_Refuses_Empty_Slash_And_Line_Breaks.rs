//! # Composite::Test::Catalogue::Coordinate_Validate_Refuses_Empty_Slash_And_Line_Breaks: coordinate validate refuses empty slash and line breaks

#[test]
fn Fn() {
	Coordinate::Validate::Fn(&Coordinate::Parse::Fn("Land/Shared"))
		.expect("valid coordinate");

	assert!(Coordinate::Validate::Fn(&Coordinate::New::Fn(Vec::new())).is_ok());

	assert!(
		Coordinate::Validate::Fn(&Coordinate::New::Fn(vec![
			"Land".to_string(),
			String::new()
		]))
		.is_err()
	);

	assert!(
		Coordinate::Validate::Fn(&Coordinate::New::Fn(vec![
			"Land/Shared".to_string()
		]))
		.is_err()
	);

	assert!(
		Coordinate::Validate::Fn(&Coordinate::New::Fn(vec![
			"Land\nShared".to_string()
		]))
		.is_err()
	);

	assert!(
		Coordinate::Validate::Fn(&Coordinate::New::Fn(vec![
			"Land\tShared".to_string()
		]))
		.is_err()
	);

	assert!(
		Coordinate::Validate::Fn(&Coordinate::New::Fn(vec![
			"Land\rShared".to_string()
		]))
		.is_err()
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
