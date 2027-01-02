//! # Constructive::Test::Binary::a_found_binary_is_absolute: a found binary is absolute

#[test]
fn Fn() {
	let Fixture = Fixture::New("absolute");

	let Found = Fixture.Put("debug", "Rest");

	let Resolved =
		Constructive::Requirement::Binary::Fn("Rest", &Fixture.Root, false);

	assert_eq!(Resolved, Found);

	assert!(
		std::path::Path::new(&Resolved).is_absolute(),
		"a target binary resolves under the root, not the caller's cwd: \
		 {Resolved}"
	);
}

use std::path::PathBuf;

use crate::Support::Fixture::SupportFixtureRow as Fixture;
