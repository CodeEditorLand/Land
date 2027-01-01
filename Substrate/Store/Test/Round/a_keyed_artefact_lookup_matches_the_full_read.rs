//! # LibraryStore::Test::Round::a_keyed_artefact_lookup_matches_the_full_read: a keyed artefact lookup matches the full read
//!
//! ## Contract
//!
//! - `Fn` pins the `a_keyed_artefact_lookup_matches_the_full_read` case as
//!   authored: the keyed lookup equals the `Ask::Fn` row for a present pair,
//!   answers `None` for an absent pair, refuses an absent store by name, and
//!   reports the same fault as the full read for a malformed record. A one-need
//!   `Junction::Fn` resolves a valid key beside a malformed row under another
//!   key.

#[test]
fn Fn() {

	let Fixture = Fixture::New("keyed");

	let First = LibraryStore::Runtime::Publish::Fn(
		&Fixture.Store(),

		"Rest",

		"Tree",

		&Fixture.Tree(),

		"Server",
	)
	.expect("publishes");

	let Second = LibraryStore::Runtime::Publish::Fn(
		&Fixture.Store(),

		"Sky",

		"Pages",

		&Fixture.Tree(),

		"Server",
	)
	.expect("publishes");

	let All = LibraryStore::Runtime::Ask::Fn(&Fixture.Store()).expect("asks");

	let Present =
		LibraryStore::Runtime::Ask::One::Fn(&Fixture.Store(), "Rest", "Tree")
			.expect("asks one")
			.expect("the published pair is present");

	assert_eq!(Present, First, "the keyed lookup returns the published record");

	assert_eq!(
		Some(&Present),

		All.iter().find(|Each| Each.Element == "Rest" && Each.Kind == "Tree"),

		"the keyed lookup equals the full-read row"
	);

	assert_eq!(
		LibraryStore::Runtime::Ask::One::Fn(&Fixture.Store(), "Sky", "Pages")
			.expect("asks one")
			.expect("the second pair is present"),

		Second,

		"the keyed lookup selects the asked key, not the first row"
	);

	assert_eq!(
		LibraryStore::Runtime::Ask::One::Fn(&Fixture.Store(), "Rest", "Absent")
			.expect("asks one"),

		None,

		"an absent pair answers None"
	);

	let Missing = Fixture.Root.join("Absent.redb");

	let Missing_Fault =
		LibraryStore::Runtime::Ask::One::Fn(&Missing, "Rest", "Tree")
			.expect_err("an absent store is refused");

	assert!(
		Missing_Fault.contains("store absent"),

		"the absent-store refusal is named, got: {Missing_Fault}"
	);

	assert!(
		Missing_Fault.contains(&Missing.display().to_string()),

		"the absent-store refusal names the store, got: {Missing_Fault}"
	);

	Malformed(
		"keyed-schema",

		br#"{"Schema":"Land.Knowledge.Artefact/1","Element":"Rest","Kind":"Tree","At":"tree","Digest":"d","Variant":""}"#,
	);

	Malformed("keyed-json", b"{not json");

	let Missing_Element = format!(
		r#"{{"Schema":"{}","Element":"","Kind":"Tree","At":"tree","Digest":"d","Variant":""}}"#,

		LibraryStore::Runtime::Publish::SCHEMA::Const
	);

	Malformed("keyed-element", Missing_Element.as_bytes());

	let Isolated = Fixture::New("keyed-isolation");

	Write_Raw(&Isolated.Store(), &[("Rest/Tree", b"{not json")]);

	let Valid = LibraryStore::Runtime::Publish::Fn(
		&Isolated.Store(),

		"Sky",

		"Pages",

		&Isolated.Tree(),

		"Server",
	)
	.expect("publishes beside the malformed row");

	let Valid_One =
		LibraryStore::Runtime::Ask::One::Fn(&Isolated.Store(), "Sky", "Pages")
			.expect("the valid key is read")
			.expect("the valid row is present");

	assert_eq!(Valid_One, Valid);

	assert_eq!(
		LibraryStore::Runtime::Ask::One::Fn(&Isolated.Store(), "Sky", "Absent")
			.expect("the absent key is answered"),

		None,

		"a keyed miss does not parse a malformed row under another key"
	);

	let Full_Fault = LibraryStore::Runtime::Ask::Fn(&Isolated.Store())
		.expect_err("the full read parses the malformed row");

	let Keyed_Fault =
		LibraryStore::Runtime::Ask::One::Fn(&Isolated.Store(), "Rest", "Tree")
			.expect_err("the keyed read refuses the malformed row");

	assert_eq!(
		Keyed_Fault, Full_Fault,

		"the keyed read reports the same fault as the full read"
	);

	let Junction = LibraryStore::Runtime::Junction::Fn(
		&Isolated.Store(),

		&Need("Sky", "Pages", "Server"),
	)
	.expect("the one-need junction reads the valid key");

	assert_eq!(
		Junction.State,

		LibraryStore::Runtime::Junction::State::JunctionStateEnum::Closed,

		"the one-need junction does not parse the malformed row under another key"
	);
}

/// A malformed record under the asked key is refused by both readers with the
/// same fault.
fn Malformed(Name:&str, Bytes:&[u8]) {

	let Fixture = Fixture::New(Name);

	Write_Raw(&Fixture.Store(), &[("Rest/Tree", Bytes)]);

	let Full = LibraryStore::Runtime::Ask::Fn(&Fixture.Store())
		.expect_err("the full read refuses the malformed record");

	let Keyed =
		LibraryStore::Runtime::Ask::One::Fn(&Fixture.Store(), "Rest", "Tree")
			.expect_err("the keyed read refuses the malformed record");

	assert_eq!(
		Keyed, Full,

		"the keyed read reports the same fault as the full read"
	);
}

/// Write raw rows into a fresh store so a malformed record can be exercised.
fn Write_Raw(Store:&Path, Rows:&[(&str, &[u8])]) {

	let Inner = redb::Database::create(Store).expect("store");

	let Write = Inner.begin_write().expect("write");

	{
		let mut At = Write
			.open_table(
				Tabular::Storage::Table::Structure::Record::Artefact::Const,
			)
			.expect("table");

		for (Key, Bytes) in Rows {
			At.insert(*Key, *Bytes).expect("insert");
		}
	}

	Write.commit().expect("commit");
}

use std::path::Path;

use redb::{ReadableDatabase, ReadableTable};

use crate::Support::Shared::{Fixture::Struct as Fixture, Need::Fn as Need};
