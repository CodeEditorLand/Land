//! # LibraryStore::Test::Round::snapshot_loads_every_table_in_one_open: snapshot loads every table in one open
//!
//! ## Contract
//!
//! - `Fn` pins the `snapshot_loads_every_table_in_one_open` case as authored.

#[test]
fn Fn() {

	let Fixture = Fixture::New("snapshot");

	LibraryStore::Runtime::Publish::Fn(
		&Fixture.Store(),

		"Rest",

		"Tree",

		&Fixture.Tree(),

		"Server",
	)
	.expect("publishes");

	let Snapshot =
		LibraryStore::Foundation::Snapshot::Load::Fn(&Fixture.Store())
			.expect("loads");

	assert_eq!(Snapshot.Artefacts.len(), 1);

	assert_eq!(Snapshot.Artefacts[0].Element, "Rest");

	assert!(Snapshot.Services.is_empty());

	assert!(Snapshot.Claims.is_empty());
}

use std::path::Path;

use redb::{ReadableDatabase, ReadableTable};

use crate::Support::Shared::Fixture::Struct as Fixture;
