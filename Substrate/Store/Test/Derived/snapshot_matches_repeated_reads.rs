//! # LibraryStore::Test::Derived::snapshot_matches_repeated_reads: one snapshot equals repeated Read::Fn

fn Metadata_Value(Store:&std::path::Path, Key:&str) -> Option<Vec<u8>> {

	let DB = redb::Database::open(Store).expect("opens");

	let Read = DB.begin_read().expect("begins");

	let Table = match Read.open_table(
		Tabular::Storage::Table::Foundation::Identity::Metadata::Const,
	) {
		Ok(Table) => Table,

		Err(_) => return None,
	};

	Table.get(Key).expect("gets").map(|Guard| Guard.value().to_vec())
}

fn Put_Metadata(Store:&std::path::Path, Key:&str, Bytes:&[u8]) {

	let DB = redb::Database::open(Store).expect("opens");

	let Write = DB.begin_write().expect("begins");

	{
		let Metadata:redb::TableDefinition<
			'static,

			&'static str,

			&'static [u8],

		> = redb::TableDefinition::new("Metadata");

		let mut Table = Write.open_table(Metadata).expect("opens");

		Table.insert(Key, Bytes).expect("writes");
	}

	Write.commit().expect("commits");
}

fn Remove_Metadata(Store:&std::path::Path, Key:&str) {

	let DB = redb::Database::open(Store).expect("opens");

	let Write = DB.begin_write().expect("begins");

	{
		let Metadata:redb::TableDefinition<
			'static,

			&'static str,

			&'static [u8],

		> = redb::TableDefinition::new("Metadata");

		let mut Table = Write.open_table(Metadata).expect("opens");

		Table.remove(Key).expect("removes");
	}

	Write.commit().expect("commits");
}

fn Make(Kind:Kind::Enum, Key:&str) -> Row::Type {

	Row::Type {
		Kind,

		Key:Key.to_string(),

		Values:vec![Column::Type {
			Name:String::from("Kind"),

			Value:Value::Enum::Text(String::from("Test")),
		}],

		Provenance:String::from("Test.Derived"),

		Source_Digest:String::new(),
	}
}

#[test]
fn Fn() {

	let Store = crate::Support::Shared::Scratch::Fn("derived-snapshot");

	let Protocol = Row::Type {
		Kind:Kind::Enum::MainThreadProtocol,

		Key:String::from("protocol.sample"),

		Values:vec![
			Column::Type {
				Name:String::from("Direction"),

				Value:Value::Enum::Text(String::from("CocoonToMain")),
			},

			Column::Type {
				Name:String::from("ParameterShape"),

				Value:Value::Enum::TextList(vec![String::from("id")]),
			},

			Column::Type {
				Name:String::from("Event"),

				Value:Value::Enum::Flag(true),
			},
		],

		Provenance:String::from("Test.Derived"),

		Source_Digest:String::new(),
	};

	let Rows = vec![
		Make(Kind::Enum::DecisionPolicy, "z.method"),

		Make(Kind::Enum::DecisionPolicy, "a.method"),

		Row::Type {
			Kind:Kind::Enum::StateAuthority,

			Key:String::from("terminal"),

			Values:vec![Column::Type {
				Name:String::from("Authority"),

				Value:Value::Enum::Text(String::from("Mountain")),
			}],

			Provenance:String::from("Test.Derived"),

			Source_Digest:String::new(),
		},

		Protocol.clone(),
	];

	Publish::Fn(&Store, &Rows).expect("publishes");

	// One snapshot reads several published kinds in one open/read transaction
	// and returns exactly what repeated single-kind reads return.
	let Snapshot =
		LibraryStore::Derived::Read::Snapshot::Fn(&Store).expect("snapshot");

	for Kind in [
		Kind::Enum::DecisionPolicy,

		Kind::Enum::StateAuthority,

		Kind::Enum::MainThreadProtocol,

		Kind::Enum::CrossLanguage,
	] {
		let From_Snapshot = Snapshot.Read(Kind).expect("snapshot reads kind");

		let Repeated =
			LibraryStore::Derived::Read::Fn(&Store, Kind).expect("reads kind");

		assert_eq!(From_Snapshot, Repeated, "kind {:?}", Kind);
	}

	assert_eq!(
		Snapshot
			.Read(Kind::Enum::DecisionPolicy)
			.expect("reads sorted")
			.iter()
			.map(|Row| Row.Key.as_str())
			.collect::<Vec<_>>(),

		vec!["a.method", "z.method"]
	);

	assert!(
		Snapshot.Read(Kind::Enum::CrossLanguage).expect("empty").is_empty()
	);

	assert_eq!(
		Snapshot.Read(Kind::Enum::StateAuthority).expect("reads state"),

		vec![Rows[2].clone()]
	);

	assert_eq!(
		Snapshot.Read(Kind::Enum::MainThreadProtocol).expect("reads protocol"),

		vec![Protocol.clone()]
	);

	drop(Snapshot);

	// Negative control: a digest mismatch is refused by both entry points with
	// the identical error, and another kind stays readable through the same
	// snapshot.
	let Original =
		Metadata_Value(&Store, "Metadata/derived/MainThreadProtocol")
			.expect("metadata row");

	let mut Bad_Digest:serde_json::Value =
		serde_json::from_slice(&Original).expect("decodes");

	Bad_Digest["Digest"] = serde_json::Value::String("0".repeat(64));

	Put_Metadata(
		&Store,

		"Metadata/derived/MainThreadProtocol",

		&serde_json::to_vec(&Bad_Digest).expect("encodes"),
	);

	let Single_Error =
		LibraryStore::Derived::Read::Fn(&Store, Kind::Enum::MainThreadProtocol)
			.expect_err("single read refuses digest mismatch");

	let Snapshot = LibraryStore::Derived::Read::Snapshot::Fn(&Store)
		.expect("snapshot after tamper");

	let Multi_Error = Snapshot
		.Read(Kind::Enum::MainThreadProtocol)
		.expect_err("snapshot refuses digest mismatch");

	assert_eq!(Multi_Error, Single_Error);

	assert!(Multi_Error.contains("digest"), "problem was: {Multi_Error}");

	assert_eq!(
		Snapshot.Read(Kind::Enum::DecisionPolicy).expect("other kind readable"),

		vec![Rows[1].clone(), Rows[0].clone()]
	);

	drop(Snapshot);

	Put_Metadata(&Store, "Metadata/derived/MainThreadProtocol", &Original);

	// Negative control: rows without metadata are refused identically.
	Remove_Metadata(&Store, "Metadata/derived/StateAuthority");

	let Single_Error =
		LibraryStore::Derived::Read::Fn(&Store, Kind::Enum::StateAuthority)
			.expect_err("single read refuses missing metadata");

	let Snapshot = LibraryStore::Derived::Read::Snapshot::Fn(&Store)
		.expect("snapshot after metadata removal");

	let Multi_Error = Snapshot
		.Read(Kind::Enum::StateAuthority)
		.expect_err("snapshot refuses missing metadata");

	assert_eq!(Multi_Error, Single_Error);

	assert!(Multi_Error.contains("metadata"), "problem was: {Multi_Error}");

	drop(Snapshot);

	let _ = std::fs::remove_file(&Store);
}

use redb::{ReadableDatabase, ReadableTable};

use LibraryStore::Derived::{Column, Kind, Publish, Row, Value};
