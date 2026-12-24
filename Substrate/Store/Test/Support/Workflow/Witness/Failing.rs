//! # LibraryStore::Test::Support::Workflow::Witness::Failing: Failing fixture
//!
//! ## Contract
//!
//! - `Module` provides the `Failing` fixture.
//! - The failing witness example: an `Err` probe carrying a symptom.

use std::path::Path;

LibraryStore::Workflow::Witness! {
	Name: Failing_Probe,

	Element: "Store",

	Subject: "Test/Witness",

	Expected: "a probe that refuses names the symptom",

	Gate: "cargo test -p Store --test Witness",

	Probe: |_Store: &std::path::Path| Err(String::from("symptom observed"))
}
