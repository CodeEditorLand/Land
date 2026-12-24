//! # LibraryStore::Test::Round::publishing_an_absent_address_is_refused: publishing an absent address is refused
//!
//! ## Contract
//!
//! - `Fn` pins the `publishing_an_absent_address_is_refused` case as authored.

#[test]
fn Fn() {
	let Fixture = Fixture::New("absent");

	let Fault = LibraryStore::Runtime::Publish::Fn(
		&Fixture.Store(),
		"Rest",
		"Tree",
		&Fixture.Root.join("nothing-here").display().to_string(),
		"Server",
	)
	.unwrap_err();

	assert!(
		Fault.contains("artefact absent"),
		"expected a refusal naming the address, got: {Fault}"
	);

	// The refusal happened before the transaction: nothing was written.
	let Readiness =
		LibraryStore::Runtime::Poll::Fn(&Fixture.Store(), &[Need("Rest", "Tree", "")]);

	assert!(
		Readiness.is_err() || Readiness.unwrap().Published == 0,
		"a refused publish must not leave a record"
	);
}

use std::path::Path;
use redb::{ReadableDatabase, ReadableTable};
use crate::Support::Shared::Fixture::Struct as Fixture;
use crate::Support::Shared::Need::Fn as Need;
