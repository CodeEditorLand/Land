//! # LibraryStore::Test::HostProvider::Contract_And_Provider_Round_Trip: Contract And Provider Round Trip
//!
//! ## Contract
//!
//! - `Fn` pins the `Contract_And_Provider_Round_Trip` case as authored.

#[test]
fn Fn() {

	let At = Scratch("host-provider");

	Host::Declaration::Contract::Write(
		&At,

		&Host::Declaration::Contract::Defaults(),
	)
	.expect("writes contracts");

	Host::Dispersion::Provider::Write(
		&At,

		&Host::Dispersion::Provider::Defaults(),
	)
	.expect("writes providers");

	assert_eq!(
		Host::Declaration::Contract::Read(&At).expect("reads contracts").len(),

		1
	);

	let Back = Host::Dispersion::Provider::Read(&At).expect("reads providers");

	assert_eq!(Back.len(), 1);

	assert_eq!(Back[0].ID, "Tauri");

	let _ = std::fs::remove_file(&At);
}

use std::path::Path;

use LibraryStore::Interface::Host;

use crate::Support::{
	Interface::HostProvider::Provider::Fn as Provider,
	Shared::Scratch::Fn as Scratch,
};
