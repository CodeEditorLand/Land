//! # LibraryStore::Test::Support::Shared::Scratch: a fresh scratch store path
//!
//! ## Contract
//!
//! - `Fn(<Name>)` returns a non-existent
//!   `<temp>/land-store-<Name>-<pid>.redb` path after removing any leftover
//!   file at that path.

/// A fresh, non-existent store path for a test.
pub fn Fn(Name:&str) -> PathBuf {
	let At = std::env::temp_dir()
		.join(format!("land-store-{Name}-{}.redb", std::process::id()));

	let _ = std::fs::remove_file(&At);

	At
}

use std::path::PathBuf;
