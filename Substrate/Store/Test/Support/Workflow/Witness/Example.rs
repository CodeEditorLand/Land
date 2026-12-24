//! # LibraryStore::Test::Support::Workflow::Witness::Example: Example fixture
//!
//! ## Contract
//!
//! - `Module` provides the `Example` fixture.
//! - The passing witness example: an `Ok(())` probe.

use std::path::Path;

LibraryStore::Workflow::Witness! {
	Name: Example_Probe,

	Element: "Store",

	Subject: "Test/Witness",

	Expected: "the probe body runs and returns Ok",

	Gate: "cargo test -p Store --test Witness",

	Probe: |_Store: &std::path::Path| Ok(())
}
