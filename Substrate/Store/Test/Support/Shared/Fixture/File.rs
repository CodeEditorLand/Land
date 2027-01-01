//! # LibraryStore::Test::Support::Shared::Fixture::File: write a fixture file
//!
//! ## Contract
//!
//! - `File(<Relative>, <Text>)` writes `<Text>` to `<Root>/<Relative>`,
//!   creating parents as needed, and returns the path.

impl SharedFixture {
	/// Write `<Text>` to `<Root>/<Relative>`, creating parents as needed, and
	/// return the path.
	///
	/// # Panics
	///
	/// Panics when the parent directory or file cannot be created or written.
	pub fn File(&self, Relative: &str, Text: &str) -> PathBuf {
		let At = self.Root.join(Relative);

		if let Some(Parent) = At.parent() {
			std::fs::create_dir_all(Parent).expect("scratch parent");
		}

		std::fs::write(&At, Text).expect("scratch file");

		At
	}
}

use std::path::PathBuf;

use super::SharedFixture;
