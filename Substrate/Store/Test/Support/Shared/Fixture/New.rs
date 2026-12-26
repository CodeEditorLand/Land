//! # LibraryStore::Test::Support::Shared::Fixture::New: create a fixture directory
//!
//! ## Contract
//!
//! - `New(<Name>)` creates a fresh `<temp>/land-fixture-<Name>-<pid>.dir` with
//!   `tree/one.js`.

impl Struct {

	/// Create a fresh fixture directory with a seeded `tree/one.js`.
	///
	/// # Panics
	///
	/// Panics when the scratch directory or seed file cannot be created.
	pub fn New(Name:&str) -> Self {
		let Root = std::env::temp_dir()
			.join(format!("land-fixture-{Name}-{}.dir", std::process::id()));

		let _ = std::fs::remove_dir_all(&Root);

		std::fs::create_dir_all(Root.join("tree")).expect("scratch directory");

		std::fs::write(Root.join("tree").join("one.js"), "alpha")
			.expect("scratch tree");

		Self { Root }
	}
}

use super::Struct;
