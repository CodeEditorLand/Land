//! # Constructive::Test::Binary::a_release_build_prefers_the_release_binary

use std::path::PathBuf;

use crate::Support::Fixture::Struct as Fixture;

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
