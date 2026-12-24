//! # LibraryStore::Test::Host::a_host_without_a_root_and_a_bad_entry_are_refused: a host without a root and a bad entry are refused
//!
//! ## Contract
//!
//! - `Fn` pins the `a_host_without_a_root_and_a_bad_entry_are_refused` case as authored.

use crate::Support::Shared::Fixture::Struct as Fixture;
use crate::Support::Interface::Host::Host::Fn as Host;
use crate::Support::Interface::Host::Entry::Fn as Entry;

#[test]
fn Fn() {
	let Fixture = Fixture::New("refuse");

	let Store = Fixture.Store();

	let Fault = LibraryStore::Interface::Host::Write(&Store, &[Host("Tauri", "", "")])
		.unwrap_err();

	assert!(Fault.contains("root"), "error names the root: {Fault}");

	let Fault = LibraryStore::Interface::Host::Declaration::Entry::Write(
		&Store,
		&[Entry("Tauri", "", "x", "Disk")],
	)
	.unwrap_err();

	assert!(
		Fault.contains("source address"),
		"error names the source address: {Fault}"
	);

	let Fault = LibraryStore::Interface::Host::Declaration::Entry::Write(
		&Store,
		&[Entry("Tauri", "a", "b", "Magic")],
	)
	.unwrap_err();

	assert!(Fault.contains("Magic"), "error names the mode: {Fault}");
}
