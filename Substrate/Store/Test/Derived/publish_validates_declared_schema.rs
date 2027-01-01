//! # LibraryStore::Test::Derived::publish_validates_declared_schema: publish refuses undeclared columns and seals schema metadata

#[test]
fn Fn() {
	let Store = crate::Support::Shared::Scratch::Fn("derived-schema-validate");

	let Valid = Row::DerivedRowType {
		Kind: Kind::DerivedKindEnum::CrossLanguage,

		Key: String::from("Sample"),

		Values: vec![
			Column::DerivedColumn {
				Name: String::from("Contract"),

				Value: Value::DerivedValueEnum::Text(String::from("Sample")),
			},
			Column::DerivedColumn {
				Name: String::from("Fields"),

				Value: Value::DerivedValueEnum::TextList(vec![String::from(
					"id:string",
				)]),
			},
		],

		Provenance: String::from("Test.Derived"),

		Source_Digest: String::new(),
	};

	assert_eq!(Publish::Fn(&Store, &[Valid.clone()]).expect("publishes"), 1);

	assert_eq!(
		Read::Fn(&Store, Kind::DerivedKindEnum::CrossLanguage).expect("reads"),
		vec![Valid.clone()]
	);

	// The metadata row declares the registry tag, digest algorithm, digest and
	// row count.
	let Bytes = {
		let DB = redb::Database::open(&Store).expect("opens");

		let Read_Tx = DB.begin_read().expect("begins");

		let Table = Read_Tx
			.open_table(
				Tabular::Storage::Table::Foundation::Identity::Metadata::Const,
			)
			.expect("opens metadata");

		let Bytes = Table
			.get("Metadata/derived/CrossLanguage")
			.expect("gets")
			.expect("row")
			.value()
			.to_vec();

		Bytes
	};

	let Metadata: serde_json::Value =
		LibraryStore::Foundation::Metadata::Decode(&Bytes)
			.expect("decodes metadata");

	let Expected_Schema = Kind::DerivedKindEnum::CrossLanguage.Schema();

	assert_eq!(
		Metadata.get("Schema").and_then(|Each| Each.as_str()),
		Some(Expected_Schema.as_str())
	);

	assert_eq!(
		Metadata.get("DigestAlgorithm").and_then(|Each| Each.as_str()),
		Some("Land.Derived.Digest/1")
	);

	assert_eq!(Metadata.get("Rows").and_then(|Each| Each.as_u64()), Some(1));

	assert_eq!(
		Metadata
			.get("Digest")
			.and_then(|Each| Each.as_str())
			.map(|Each| Each.len()),
		Some(64)
	);

	// An undeclared column is refused and leaves the store unchanged.
	let mut Undeclared = Valid.clone();

	Undeclared.Key = String::from("Other");

	Undeclared.Values.push(Column::DerivedColumn {
		Name: String::from("Owner"),

		Value: Value::DerivedValueEnum::Text(String::from("Sky")),
	});

	let Problem = Publish::Fn(&Store, &[Undeclared])
		.expect_err("undeclared column refused");

	assert!(Problem.contains("undeclared column"), "problem was: {Problem}");

	// A wrong shape is refused and leaves the store unchanged.
	let mut Wrong = Valid.clone();

	Wrong.Key = String::from("Other");

	Wrong.Values[0].Value = Value::DerivedValueEnum::Flag(true);

	let Problem =
		Publish::Fn(&Store, &[Wrong]).expect_err("wrong shape refused");

	assert!(Problem.contains("shape"), "problem was: {Problem}");

	assert_eq!(
		Read::Fn(&Store, Kind::DerivedKindEnum::CrossLanguage).expect("reads"),
		vec![Valid]
	);

	let _ = std::fs::remove_file(&Store);
}

use redb::{ReadableDatabase, ReadableTable};
use LibraryStore::Derived::{Column, Kind, Publish, Read, Row, Value};
