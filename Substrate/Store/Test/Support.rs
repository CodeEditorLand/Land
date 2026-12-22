//! # LibraryStore::Test::Support: shared scratch store paths and fixture directories
//!
//! ## Contract
//!
//! - `Scratch(<Name>)` MUST return a non-existent
//!   `<temp>/land-store-<Name>-<pid>.redb` path after removing any leftover
//!   file at that path.
//! - `Fixture::New(<Name>)` MUST create a fresh
//!   `<temp>/land-fixture-<Name>-<pid>.dir` containing `tree/one.js`, and
//!   `Drop` MUST remove the directory tree.
//! - `Fixture::Store()`, `Tree()`, `Dir(<Relative>)` and `File(<Relative>,
//!   <Text>)` MUST return paths under the fixture root, creating directories or
//!   writing files as needed.
//! - Refuses an I/O failure when creating or writing fixture entries
//!   (mechanism: panic from `expect`).
//!
//! ## Limits
//!
//! - Names are scoped by process id, not by uniqueness within one process;
//!   tests must pass distinct names to avoid sharing paths.
//! - `Scratch` removes only the store file, not sibling fixture directories.
//!
//! Because: every integration test needs an isolated store and repeated scratch
//! setup was duplicated across the test files.

#![allow(dead_code)]

use std::path::PathBuf;

/// A fresh, non-existent store path for a test.
pub fn Scratch(Name:&str) -> PathBuf {

	let At = std::env::temp_dir()
		.join(format!("land-store-{Name}-{}.redb", std::process::id()));

	let _ = std::fs::remove_file(&At);

	At
}

/// A scratch directory with a seeded `tree/` and a store path, removed when the
/// value drops: the shared shape the fixture-based tests used to repeat.
pub struct Fixture {

	/// The fixture's scratch root directory; removed when the value drops.
	pub Root:PathBuf,
}

impl Fixture {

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

	/// The path of the fixture's `Knowledge.redb` store (not created until
	/// opened).
	pub fn Store(&self) -> PathBuf { self.Root.join("Knowledge.redb") }

	/// The absolute path of the fixture's seeded `tree/` directory as text.
	pub fn Tree(&self) -> String {
		self.Root.join("tree").display().to_string()
	}

	/// Create and return `<Root>/<Relative>` as a directory.
	///
	/// # Panics
	///
	/// Panics when the directory cannot be created.
	pub fn Dir(&self, Relative:&str) -> PathBuf {
		let At = self.Root.join(Relative);

		std::fs::create_dir_all(&At).expect("scratch directory");

		At
	}

	/// Write `<Text>` to `<Root>/<Relative>`, creating parents as needed, and
	/// return the path.
	///
	/// # Panics
	///
	/// Panics when the parent directory or file cannot be created or written.
	pub fn File(&self, Relative:&str, Text:&str) -> PathBuf {
		let At = self.Root.join(Relative);

		if let Some(Parent) = At.parent() {
			std::fs::create_dir_all(Parent).expect("scratch parent");
		}

		std::fs::write(&At, Text).expect("scratch file");

		At
	}
}

impl Drop for Fixture {

	fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.Root); }
}
