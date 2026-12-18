//! Shared test helper: one fresh store path per test.
//!
//! Every integration test in this directory creates its own scratch store;
//! the naming and cleanup live here once (`Scratch("name")` returns a
//! non-existent `<temp>/land-store-<name>-<pid>.redb`).

#![allow(dead_code)]

use std::path::PathBuf;

/// A fresh, non-existent store path for a test.
pub fn Scratch(Name:&str) -> PathBuf {
	let At = std::env::temp_dir().join(format!(
		"land-store-{Name}-{}.redb",
		std::process::id()
	));

	let _ = std::fs::remove_file(&At);

	At
}
