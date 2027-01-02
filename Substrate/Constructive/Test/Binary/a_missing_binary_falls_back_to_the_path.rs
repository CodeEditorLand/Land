//! # Constructive::Test::Binary::a_missing_binary_falls_back_to_the_path: a missing binary falls back to the path

#[test]
fn Fn() {
	let Fixture = Fixture::New("path");

	assert_eq!(
		Constructive::Requirement::Binary::Fn("Rest", &Fixture.Root, false),
		"Rest"
	);

	assert_eq!(
		Constructive::Requirement::Binary::Fn("Maintain", &Fixture.Root, true),
		"Maintain"
	);
}

use std::path::PathBuf;

use crate::Support::Fixture::SupportFixtureRow as Fixture;
