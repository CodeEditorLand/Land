//! # LibraryStore::Test::Round::a_record_from_an_older_schema_is_refused: a record from an older schema is refused
//!
//! ## Contract
//!
//! - `Fn` pins the `a_record_from_an_older_schema_is_refused` case as authored.

#[test]
fn Fn() {

	let Fixture = Fixture::New("schema");

	// Write an older-major `/1` record by hand (`/0` was the byte-fold
	// digest; both are older majors).
	//
	// The writer is dropped before the reader opens: redb holds a file lock, so
	// a process cannot read a store it is still writing - which is also why
	// `Poll` is read-only and a build publishes at the end rather than in the
	// middle.
	{
		let Inner = redb::Database::create(Fixture.Store()).expect("store");

		let Write = Inner.begin_write().expect("write");

		{
			let mut At = Write
				.open_table(
					Tabular::Storage::Table::Structure::Record::Artefact::Const,
				)
				.expect("table");

			At.insert("Rest/Tree", &br#"{"Schema":"Land.Knowledge.Artefact/1","Element":"Rest","Kind":"Tree","At":"../Rest/Target/Microsoft/VSCode","Digest":"y","Variant":""}"#[..]).expect("insert");
		}

		Write.commit().expect("commit");
	}

	// Its digest was computed under a different definition, so comparing it
	// with one this build writes would be comparing two identities that are not
	// the same thing.
	let Fault = LibraryStore::Runtime::Ask::Fn(&Fixture.Store()).unwrap_err();

	assert!(
		Fault.contains("Land.Knowledge.Artefact/1"),

		"the refusal must name the schema it found, got: {Fault}"
	);
}

use std::path::Path;

use redb::{ReadableDatabase, ReadableTable};

use crate::Support::Shared::Fixture::Struct as Fixture;
