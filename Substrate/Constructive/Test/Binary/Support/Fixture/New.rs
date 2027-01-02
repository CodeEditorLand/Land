//! # Constructive::Test::Binary::Support::Fixture::New: create a scratch fixture root named `build-binary`

impl super::SupportFixtureRow {
	pub fn New(Name: &str) -> Self {
		Self { Root: TestSupport::Scratch::Dir::Fn("build-binary", Name) }
	}
}

use std::path::PathBuf;
