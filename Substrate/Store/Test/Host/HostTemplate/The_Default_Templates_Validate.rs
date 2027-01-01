//! # LibraryStore::Test::HostTemplate::The_Default_Templates_Validate: The Default Templates Validate
//!
//! ## Contract
//!
//! - `Fn` pins the `The_Default_Templates_Validate` case as authored.

#[test]
fn Fn() {

	let Row = Host::Declaration::Template::Defaults();

	assert_eq!(Row.len(), 2, "the Tauri template and the Mock overload");

	for Each in &Row {
		assert!(
			Host::Declaration::Template::Validate(Path::new(""), Each).is_ok(),

			"template `{}` validates",

			Each.ID
		);
	}

	assert_eq!(Row[0].ID, "HostTemplate/Tauri/IPC");

	assert_eq!(Row[0].State, "Active");

	assert_eq!(Row[1].ID, "HostTemplate/Mock/IPC");

	assert_eq!(Row[1].State, "Overload");

	assert_eq!(Row[1].Ports, Row[0].Ports);
}

use std::path::Path;

use LibraryStore::Interface::Host;

use crate::Support::Shared::Scratch::Fn as Scratch;
