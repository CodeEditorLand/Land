//! # LibraryStore::Test::HostProvider::The_Tauri_Provider_Covers_Every_Contract_Port: The Tauri Provider Covers Every Contract Port
//!
//! ## Contract
//!
//! - `Fn` pins the `The_Tauri_Provider_Covers_Every_Contract_Port` case as
//!   authored.

#[test]
fn Fn() {

	let Contract = Host::Declaration::Contract::Defaults()
		.into_iter()
		.next()
		.expect("the host contract is declared");

	let Each = Provider();

	let Missing =
		Host::Dispersion::Provider::Missing_Ports::Fn(&Contract, &Each)
			.expect("binds");

	assert!(
		Missing.is_empty(),

		"the Tauri provider leaves no port unbound: {Missing:?}"
	);
}

use std::path::Path;

use LibraryStore::Interface::Host;

use crate::Support::{
	Interface::HostProvider::Provider::Fn as Provider,
	Shared::Scratch::Fn as Scratch,
};
