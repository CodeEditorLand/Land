//! # Constructive::Test::Binary::a_debug_build_prefers_the_debug_binary: a debug build prefers the debug binary

#[test]
fn Fn() {
	let Fixture = Fixture::New("debug");

	let Debug = Fixture.Put("debug", "Rest");

	let _Release = Fixture.Put("release", "Rest");

	assert_eq!(
		Constructive::Requirement::Binary::Fn("Rest", &Fixture.Root, false),
		Debug
	);
}

use std::path::PathBuf;

use crate::Support::Fixture::SupportFixtureRow as Fixture;
