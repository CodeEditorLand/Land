//! # LibraryStore::Test::Derived::digest_compatibility: legacy metadata stays readable, tampering is refused

fn Metadata_Value(Store: &std::path::Path, Key: &str) -> Option<Vec<u8>> {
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

fn Put_Metadata(Store: &std::path::Path, Key: &str, Bytes: &[u8]) {
	let DB = redb::Database::open(Store).expect("opens");

	let Write = DB.begin_write().expect("begins");

	{
		let Metadata: redb::TableDefinition<
			'static,
			&'static str,
			&'static [u8],
		> = redb::TableDefinition::new("Metadata");

		let mut Table = Write.open_table(Metadata).expect("opens");

		Table.insert(Key, Bytes).expect("writes");
	}

	Write.commit().expect("commits");
}

fn Remove_Metadata(Store: &std::path::Path, Key: &str) {
	let DB = redb::Database::open(Store).expect("opens");

	let Write = DB.begin_write().expect("begins");

	{
		let Metadata: redb::TableDefinition<
			'static,
			&'static str,
			&'static [u8],
		> = redb::TableDefinition::new("Metadata");

		let mut Table = Write.open_table(Metadata).expect("opens");

		Table.remove(Key).expect("removes");
	}

	Write.commit().expect("commits");
}

fn Put_Row(Store: &std::path::Path, Key: &str, Bytes: &[u8]) {
	let DB = redb::Database::open(Store).expect("opens");

	let Write = DB.begin_write().expect("begins");

	{
		let mut Table = Write
			.open_table(
				Tabular::Storage::Table::Derived::MainThreadProtocol::Const,
			)
			.expect("opens");

		Table.insert(Key, Bytes).expect("writes");
	}

	Write.commit().expect("commits");
}

#[test]
fn Fn() {
	let Store = crate::Support::Shared::Scratch::Fn("derived-digest");

	let Valid = Row::DerivedRowType {
		Kind: Kind::DerivedKindEnum::MainThreadProtocol,

		Key: String::from("protocol.sample"),

		Values: vec![
			Column::DerivedColumn {
				Name: String::from("Direction"),

				Value: Value::DerivedValueEnum::Text(String::from(
					"CocoonToMain",
				)),
			},
			Column::DerivedColumn {
				Name: String::from("ParameterShape"),

				Value: Value::DerivedValueEnum::TextList(vec![String::from(
					"id",
				)]),
			},
			Column::DerivedColumn {
				Name: String::from("Event"),

				Value: Value::DerivedValueEnum::Flag(true),
			},
		],

		Provenance: String::from("Test.Derived"),

		Source_Digest: String::new(),
	};

	Publish::Fn(&Store, &[Valid.clone()]).expect("publishes");

	assert_eq!(
		Read::Fn(&Store, Kind::DerivedKindEnum::MainThreadProtocol)
			.expect("reads"),
		vec![Valid.clone()]
	);

	let Original =
		Metadata_Value(&Store, "Metadata/derived/MainThreadProtocol")
			.expect("metadata row");

	// Legacy metadata without Digest, DigestAlgorithm or Rows stays readable.
	let mut Legacy: serde_json::Value =
		LibraryStore::Foundation::Metadata::Decode(&Original).expect("decodes");

	if let Some(Object) = Legacy.as_object_mut() {
		Object.remove("Digest");

		Object.remove("DigestAlgorithm");

		Object.remove("Rows");
	}

	Put_Metadata(
		&Store,
		"Metadata/derived/MainThreadProtocol",
		&serde_json::to_vec(&Legacy).expect("encodes"),
	);

	assert_eq!(
		Read::Fn(&Store, Kind::DerivedKindEnum::MainThreadProtocol)
			.expect("legacy metadata readable"),
		vec![Valid.clone()]
	);

	// A digest mismatch is refused by Read and reported by Audit.
	let mut Bad_Digest: serde_json::Value =
		LibraryStore::Foundation::Metadata::Decode(&Original).expect("decodes");

	Bad_Digest["Digest"] = serde_json::Value::String("0".repeat(64));

	Put_Metadata(
		&Store,
		"Metadata/derived/MainThreadProtocol",
		&serde_json::to_vec(&Bad_Digest).expect("encodes"),
	);

	let Problem = Read::Fn(&Store, Kind::DerivedKindEnum::MainThreadProtocol)
		.expect_err("digest mismatch refused");

	assert!(Problem.contains("digest"), "problem was: {Problem}");

	assert!(
		Audit::Fn(&Store)
			.expect("audits")
			.iter()
			.any(|Each| Each.contains("digest")),
		"audit reports the digest mismatch"
	);

	// An unknown digest algorithm is refused by Read and reported by Audit.
	let mut Bad_Algorithm: serde_json::Value =
		LibraryStore::Foundation::Metadata::Decode(&Original).expect("decodes");

	Bad_Algorithm["DigestAlgorithm"] =
		serde_json::Value::String(String::from("Land.Derived.Digest/9"));

	Put_Metadata(
		&Store,
		"Metadata/derived/MainThreadProtocol",
		&serde_json::to_vec(&Bad_Algorithm).expect("encodes"),
	);

	let Problem = Read::Fn(&Store, Kind::DerivedKindEnum::MainThreadProtocol)
		.expect_err("unknown algorithm refused");

	assert!(Problem.contains("digest algorithm"), "problem was: {Problem}");

	assert!(
		Audit::Fn(&Store)
			.expect("audits")
			.iter()
			.any(|Each| Each.contains("digest algorithm")),
		"audit reports the unknown algorithm"
	);

	// A row-count mismatch is refused by Read and reported by Audit.
	let mut Bad_Count: serde_json::Value =
		LibraryStore::Foundation::Metadata::Decode(&Original).expect("decodes");

	Bad_Count["Rows"] = serde_json::Value::from(2u64);

	Put_Metadata(
		&Store,
		"Metadata/derived/MainThreadProtocol",
		&serde_json::to_vec(&Bad_Count).expect("encodes"),
	);

	let Problem = Read::Fn(&Store, Kind::DerivedKindEnum::MainThreadProtocol)
		.expect_err("row count mismatch refused");

	assert!(Problem.contains("metadata rows"), "problem was: {Problem}");

	assert!(
		Audit::Fn(&Store)
			.expect("audits")
			.iter()
			.any(|Each| Each.contains("metadata rows")),
		"audit reports the row-count mismatch"
	);

	// A corrupted row value is refused by Read and reported by Audit.
	Put_Metadata(&Store, "Metadata/derived/MainThreadProtocol", &Original);

	let Encoded = Codec::Encode(&Valid).expect("encodes row");

	Put_Row(&Store, "protocol.sample", b"BAD!");

	let Problem = Read::Fn(&Store, Kind::DerivedKindEnum::MainThreadProtocol)
		.expect_err("corrupted row refused");

	assert!(Problem.contains("bad magic"), "problem was: {Problem}");

	assert!(
		Audit::Fn(&Store)
			.expect("audits")
			.iter()
			.any(|Each| Each.contains("does not decode")),
		"audit reports the corrupted row"
	);

	// Restore the row, remove the metadata and recover through Repair.
	Put_Row(&Store, "protocol.sample", &Encoded);

	Remove_Metadata(&Store, "Metadata/derived/MainThreadProtocol");

	let Problem = Read::Fn(&Store, Kind::DerivedKindEnum::MainThreadProtocol)
		.expect_err("missing metadata refused");

	assert!(Problem.contains("metadata"), "problem was: {Problem}");

	let Outcome = Repair::Fn(&Store).expect("repairs");

	assert!(Outcome.Kinds_Sealed >= 1);

	assert_eq!(
		Read::Fn(&Store, Kind::DerivedKindEnum::MainThreadProtocol)
			.expect("reads after repair"),
		vec![Valid]
	);

	assert!(Audit::Fn(&Store).expect("audits clean").is_empty());

	let _ = std::fs::remove_file(&Store);
}

use redb::{ReadableDatabase, ReadableTable};
use LibraryStore::Derived::{
	Audit,
	Codec,
	Column,
	Kind,
	Publish,
	Read,
	Repair,
	Row,
	Value,
};
