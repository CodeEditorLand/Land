//! # LibraryStore::Test::Constraint::desired_refuses_an_empty_host_or_conflicting_lists: desired refuses an empty host or conflicting lists
//!
//! ## Contract
//!
//! - `Fn` pins the `desired_refuses_an_empty_host_or_conflicting_lists` case as
//!   authored.

#[test]
fn Fn() {

	let Fixture = Fixture::New("refusals");

	let Store = Fixture.Store();

	let Base = LibraryStore::Contract::Constraint::Defaults()
		.into_iter()
		.next()
		.expect("default constraint row");

	let No_Host = LibraryStore::Contract::Constraint::Type {
		Host:String::new(),
		..Base.clone()
	};

	let Error = LibraryStore::Contract::Constraint::Write(&Store, &[No_Host])
		.expect_err("an empty host is refused at write");

	assert!(Error.contains("host"), "error names the host: {Error}");

	let Both = LibraryStore::Contract::Constraint::Type {
		Forbidden:vec![String::from("Window")],
		..Base.clone()
	};

	let Error = LibraryStore::Contract::Constraint::Write(&Store, &[Both])
		.expect_err("an id in both lists is refused at write");

	assert!(
		Error.contains("Window"),

		"error names the conflicting id: {Error}"
	);
}

use crate::Support::Shared::Fixture::Struct as Fixture;
