//! # Factory::Test::Library::Shape::Shape_Table_Covers_Definition: the compiled shared lexicon declares a non-empty set of uniquely named shapes, every name is non-empty, and compilation is deterministic
//!
//! ## Contract
//!
//! - The compiled shared lexicon declares a non-empty set of uniquely named
//!   shapes, every name is non-empty, and compilation is deterministic. The
//!   authored Definition.rs parity ratchet is owned by Maintain Validate
//!   (`factory-shape-definition`), not by a source-text scan here.

#[test]
fn Fn() {
	let Table = Factory::Global::Compile::Fn().expect("compile shared lexicon");

	let Names: Vec<String> =
		Table.Body.Shape.iter().map(|Each| Each.Name.clone()).collect();

	assert!(!Names.is_empty(), "compiled lexicon declares shapes");

	let mut Unique = Names.clone();

	Unique.sort();

	Unique.dedup();

	assert_eq!(Unique.len(), Names.len(), "compiled shape names are unique");

	assert!(
		Names.iter().all(|Name| !Name.is_empty()),
		"shape names are non-empty"
	);

	let Again =
		Factory::Global::Compile::Fn().expect("compile shared lexicon again");

	let Again_Names: Vec<String> =
		Again.Body.Shape.iter().map(|Each| Each.Name.clone()).collect();

	let Rows = vec![
		Carrier::Verify_Measurement_Additivity(
			Unique.len(),
			Names.len(),
			"unique shape names measure the compiled shape rows",
		),
		Carrier::Verify_Round_Trip(
			Names,
			Again_Names,
			"compiled lexicon is deterministic",
		),
	];

	assert!(Carrier::Assert_Held_Laws(&Rows).Validate().is_ok());
}
