//! Shared test helper: one fresh store path per test.
//!
//! Every integration test in this directory creates its own scratch store;
//! the naming and cleanup live here once (`Scratch("name")` returns a
//! non-existent `<temp>/land-store-<name>-<pid>.redb`).

#![allow(dead_code)]

use std::path::PathBuf;

/// A fresh, non-existent store path for a test.
pub fn Scratch(Name:&str) -> PathBuf {
	let At = std::env::temp_dir()
		.join(format!("land-store-{Name}-{}.redb", std::process::id()));

	let _ = std::fs::remove_file(&At);

	At
}

/// A scratch directory with a store and a seeded `tree/`, removed when the
/// value drops: the shared shape the fixture-based tests used to repeat.
pub struct Fixture {
	pub Root:PathBuf,
}

impl Fixture {
	pub fn New(Name:&str) -> Self {
		let Root = std::env::temp_dir()
			.join(format!("land-fixture-{Name}-{}.dir", std::process::id()));

		let _ = std::fs::remove_dir_all(&Root);

		std::fs::create_dir_all(Root.join("tree")).expect("scratch directory");

		std::fs::write(Root.join("tree").join("one.js"), "alpha")
			.expect("scratch tree");

		Self { Root }
	}

	pub fn Store(&self) -> PathBuf { self.Root.join("Knowledge.redb") }

	pub fn Tree(&self) -> String {
		self.Root.join("tree").display().to_string()
	}

	pub fn Dir(&self, Relative:&str) -> PathBuf {
		let At = self.Root.join(Relative);

		std::fs::create_dir_all(&At).expect("scratch directory");

		At
	}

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
