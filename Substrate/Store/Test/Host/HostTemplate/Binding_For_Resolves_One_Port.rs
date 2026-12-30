//! # LibraryStore::Test::HostTemplate::Binding_For_Resolves_One_Port: Binding For Resolves One Port
//!
//! ## Contract
//!
//! - `Fn` pins the `Binding_For_Resolves_One_Port` case as authored.

#[test]
fn Fn() {

	let Tauri = Host::Declaration::Template::Defaults().remove(0);

	assert_eq!(
		Host::Declaration::Template::Binding_For::Fn(&Tauri, "Invoke"),

		Some("globalThis.__LAND_HOST__?.Invoke")
	);

	assert_eq!(
		Host::Declaration::Template::Binding_For::Fn(&Tauri, "Missing"),

		None
	);
}

use std::path::Path;

use LibraryStore::Interface::Host;

use crate::Support::Shared::Scratch::Fn as Scratch;
