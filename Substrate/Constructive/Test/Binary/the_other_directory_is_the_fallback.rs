//! # Constructive::Test::Binary::the_other_directory_is_the_fallback: the other directory is the fallback

#[test]
fn Fn() {
	let Fixture = Fixture::New("fallback");

	let Release = Fixture.Put("release", "Rest");

	assert_eq!(
		Constructive::Requirement::Binary::Fn("Rest", &Fixture.Root, false),
		Release
	);

	let Debug = Fixture.Put("debug", "Maintain");

	assert_eq!(
		Constructive::Requirement::Binary::Fn("Maintain", &Fixture.Root, true),
		Debug
	);
}

use std::path::PathBuf;

use crate::Support::Fixture::SupportFixtureRow as Fixture;
