//! # Constructive::Test::Binary::the_platform_executable_suffix_is_found: the platform executable suffix is found

#[test]
fn Fn() {
	let Fixture = Fixture::New("suffix");

	let Name = format!("Rest{}", std::env::consts::EXE_SUFFIX);

	let Found = Fixture.Put("debug", &Name);

	assert_eq!(
		Constructive::Requirement::Binary::Fn("Rest", &Fixture.Root, false),
		Found
	);
}

use std::path::PathBuf;

use crate::Support::Fixture::SupportFixtureRow as Fixture;
