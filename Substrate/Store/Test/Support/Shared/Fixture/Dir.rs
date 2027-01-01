//! # LibraryStore::Test::Support::Shared::Fixture::Dir: create a fixture directory
//!
//! ## Contract
//!
//! - `Dir(<Relative>)` creates and returns `<Root>/<Relative>` as a directory.

impl SharedFixture {
	/// Create and return `<Root>/<Relative>` as a directory.
	///
	/// # Panics
	///
	/// Panics when the directory cannot be created.
	pub fn Dir(&self, Relative: &str) -> PathBuf {
		let At = self.Root.join(Relative);

		std::fs::create_dir_all(&At).expect("scratch directory");

		At
	}
}

use std::path::PathBuf;

use super::SharedFixture;
