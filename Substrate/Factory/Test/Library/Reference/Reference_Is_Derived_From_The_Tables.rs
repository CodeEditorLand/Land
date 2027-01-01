//! # Factory::Test::Library::Reference::Reference_Is_Derived_From_The_Tables: derived reference
//!
//! ## Contract
//!
//! - `Factory::Reference::Fn` is deterministic and covers every shape name
//!   compiled from the shared lexicon; no exact rendered-text snapshot is
//!   pinned.

#[test]
fn Fn() {
	let Table = Factory::Global::Compile::Fn().expect("compile shared lexicon");

	let Reference =
		Factory::Reference::Fn().expect("the shared lexicon compiles");

	assert!(!Reference.is_empty());

	assert_eq!(
		Reference,
		Factory::Reference::Fn().expect("the shared lexicon compiles again")
	);

	for Shape in &Table.Body.Shape {
		assert!(!Shape.Name.is_empty());

		assert!(
			Reference.contains(&Shape.Name),
			"reference must cover shape {}",
			Shape.Name
		);
	}

	let Rows = vec![Carrier::Verify_Round_Trip(
		Reference,
		Factory::Reference::Fn().expect("reference again"),
		"reference projection is deterministic",
	)];

	assert!(Carrier::Assert_Held_Laws(&Rows).Validate().is_ok());
}
