//! # Constructive::Test::Binary::Support::Fixture::New

impl super::SupportFixtureRow {
	pub fn New(Name: &str) -> Self {
		Self { Root: TestSupport::Scratch::Dir::Fn("build-binary", Name) }
	}
}

use std::path::PathBuf;
