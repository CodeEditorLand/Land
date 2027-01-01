//! # LibraryStore::Test::HostTemplate::Substitute_Admits_A_Complete_Target_And_Refuses_A_Partial_One: Substitute Admits A Complete Target And Refuses A Partial One
//!
//! ## Contract
//!
//! - `Fn` pins the
//!   `Substitute_Admits_A_Complete_Target_And_Refuses_A_Partial_One` case as
//!   authored.

#[test]
fn Fn() {

	let Row = Host::Declaration::Template::Defaults();

	let Tauri = Row[0].clone();

	let Mock = Row[1].clone();

	let Swap = Host::Declaration::Template::Substitute::Fn(&Tauri, &Mock)
		.expect("Mock binds every port");

	assert_eq!(Swap.ID, "HostTemplate/Tauri/IPC~Mock");

	assert_eq!(Swap.Contract, "IPC");

	assert_eq!(Swap.From, "Tauri");

	assert_eq!(Swap.To, "Mock");

	assert_eq!(Swap.State, "Active");

	assert!(
		LibraryStore::Interface::Host::Dispersion::Substitution::Validate(
			Path::new(""),

			&Swap
		)
		.is_ok(),

		"the derived substitution validates"
	);

	let mut Partial = Mock.clone();

	Partial.Bindings.pop();

	Partial.Digest = Host::Declaration::Template::Digest_For::Fn(&Partial);

	assert!(
		Host::Declaration::Template::Substitute::Fn(&Tauri, &Partial).is_err(),

		"a target missing a port is refused by name"
	);
}

use std::path::Path;

use LibraryStore::Interface::Host;

use crate::Support::Shared::Scratch::Fn as Scratch;
