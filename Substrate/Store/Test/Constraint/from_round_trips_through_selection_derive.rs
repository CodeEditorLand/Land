//! # LibraryStore::Test::Constraint::from_round_trips_through_selection_derive: from round trips through selection derive
//!
//! ## Contract
//!
//! - `Fn` pins the `from_round_trips_through_selection_derive` case as
//!   authored.

#[test]
fn Fn() {

	let Compositions = LibraryStore::Contract::Composition::Defaults();

	let Capabilities = LibraryStore::Contract::Capability::Defaults();

	let Mountain = LibraryStore::Contract::Constraint::From::Fn(
		"Mountain",

		&[(String::from("tauri_ipc"), true)],
	)
	.expect("Mountain maps to a constraint row");

	let Derived = LibraryStore::Contract::Selection::Derive::Fn(
		&Mountain,

		&Compositions,

		&Capabilities,
	)
	.expect("Mountain row derives a selection");

	assert_eq!(Derived.Composition, "Desktop+Sky");

	assert_eq!(Derived.Host, "Desktop");

	let Web_Browser = LibraryStore::Contract::Constraint::From::Fn(
		"Browser",

		&[
			(String::from("tauri_ipc"), false),

			(String::from("mountain_providers"), false),
		],
	)
	.expect("web-browser maps to a constraint row");

	let Derived = LibraryStore::Contract::Selection::Derive::Fn(
		&Web_Browser,

		&Compositions,

		&Capabilities,
	)
	.expect("web-browser row derives a selection");

	assert_eq!(Derived.Composition, "Headless");

	assert_eq!(Derived.Host, "Server");
}

use crate::Support::Shared::Fixture::Struct as Fixture;
