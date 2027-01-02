//! # LibraryStore::Test::Static::family_rows_use_the_typed_binary_codec: family writes MUST store canonical typed binary `LTF1` rows (never JSON text) and `Family::Codec::Decode` and family reads MUST round-trip them
//!
//! ## Contract
//! - Family writes MUST store canonical typed binary `LTF1` rows (never JSON
//!   text) and `Family::Codec::Decode`/family reads MUST round-trip them.
//! - Legacy JSON row bytes written before the typed codec MUST stay readable
//!   until the table is republished.

#[test]
fn Fn() {
	let Row = Change::Type {
		Path: String::from("Substrate/Store/Source/Library.rs"),

		Before: String::from("absent"),

		After: String::from("digest"),

		Predicate: String::from("test"),

		Gate: String::from("gate"),

		Verdict: String::from("landed"),

		At: String::from("2026-12-31"),
	};

	let At = Scratch("family-codec");

	Change::Write(&At, &[Row.clone()]).expect("write");

	let Raw = Raw_Row(&At, &Row.Key());

	assert!(Raw.starts_with(b"LTF1"), "family rows are LTF1 typed binary rows");

	assert!(!Raw.starts_with(b"{"), "family rows are never JSON text");

	assert_eq!(Change::Read(&At).expect("read"), vec![Row.clone()]);

	let Encoded =
		LibraryStore::Foundation::Family::Codec::Encode(&Row.Key(), &Row)
			.expect("encode");

	assert_eq!(
		LibraryStore::Foundation::Family::Codec::Decode::<Change::Type>(
			&Encoded
		)
		.expect("decode"),
		Row
	);

	let Legacy = Scratch("family-codec-legacy");

	Write_Raw(
		&Legacy,
		&Row.Key(),
		&serde_json::to_vec(&Row).expect("legacy json"),
	);

	assert_eq!(
		Change::Read(&Legacy).expect("legacy read"),
		vec![Row],
		"legacy JSON rows stay readable until republish"
	);

	let _ = std::fs::remove_file(&At);

	let _ = std::fs::remove_file(&Legacy);
}

fn Raw_Row(At: &std::path::Path, Key: &str) -> Vec<u8> {
	let Db = Database::open(At).expect("open");

	let Read = Db.begin_read().expect("read");

	let Table = Read
		.open_table(Tabular::Storage::Table::Contract::Command::Change::Const)
		.expect("table");

	Table.get(Key).expect("get").expect("row").value().to_vec()
}

fn Write_Raw(At: &std::path::Path, Key: &str, Bytes: &[u8]) {
	let Db = Database::create(At).expect("create");

	let Write = Db.begin_write().expect("write");

	{
		let mut Table = Write
			.open_table(
				Tabular::Storage::Table::Contract::Command::Change::Const,
			)
			.expect("table");

		Table.insert(Key, Bytes).expect("insert");
	}

	Write.commit().expect("commit");
}

use LibraryStore::Knowledge::Change;
use redb::{Database, ReadableDatabase, ReadableTable};

use crate::Support::Shared::Scratch::Fn as Scratch;
