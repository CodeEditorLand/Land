//! # LibraryStore::Test::HostTemplate::Templates_Round_Trip_Through_The_Store: Templates Round Trip Through The Store
//!
//! ## Contract
//!
//! - `Fn` pins the `Templates_Round_Trip_Through_The_Store` case as authored.

#[test]
fn Fn() {

	let At = Scratch("host-template");

	Host::Declaration::Template::Write(
		&At,

		&Host::Declaration::Template::Defaults(),
	)
	.expect("writes templates");

	let Back = Host::Declaration::Template::Read(&At).expect("reads templates");

	assert_eq!(Back.len(), 2);

	assert_eq!(Back[0].ID, "HostTemplate/Mock/IPC");

	let _ = std::fs::remove_file(&At);
}

use std::path::Path;

use LibraryStore::Interface::Host;

use crate::Support::Shared::Scratch::Fn as Scratch;
