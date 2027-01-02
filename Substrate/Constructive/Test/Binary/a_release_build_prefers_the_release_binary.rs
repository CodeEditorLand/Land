//! # Constructive::Test::Binary::a_release_build_prefers_the_release_binary: a release build prefers the release binary

#[test]
fn Fn() {
	let Fixture = Fixture::New("release");

	let _Debug = Fixture.Put("debug", "Maintain");

	let Release = Fixture.Put("release", "Maintain");

	assert_eq!(
		Constructive::Requirement::Binary::Fn("Maintain", &Fixture.Root, true),
		Release
	);
}

use std::path::PathBuf;

use crate::Support::Fixture::SupportFixtureRow as Fixture;
