//! # LibraryStore::Test::Constraint::from_electron_is_refused_by_name: from electron is refused by name
//!
//! ## Contract
//!
//! - `Fn` pins the `from_electron_is_refused_by_name` case as authored.

#[test]
fn Fn() {

	let Features = vec![(String::from("tauri_ipc"), true)];

	let Error =
		LibraryStore::Contract::Constraint::From::Fn("Electron", &Features)
			.expect_err("Electron has no destination yet");

	assert!(
		Error.contains("Electron") && Error.contains("destination"),

		"error names the Electron host: {Error}"
	);
}

use crate::Support::Shared::Fixture::Struct as Fixture;
