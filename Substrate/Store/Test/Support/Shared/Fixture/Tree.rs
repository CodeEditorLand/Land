//! # LibraryStore::Test::Support::Shared::Fixture::Tree: the seeded tree path
//!
//! ## Contract
//!
//! - `Tree` returns the absolute path of the seeded `tree/` directory as text.

impl SharedFixture {

	/// The absolute path of the fixture's seeded `tree/` directory as text.
	pub fn Tree(&self) -> String {
		self.Root.join("tree").display().to_string()
	}
}

use super::SharedFixture;
