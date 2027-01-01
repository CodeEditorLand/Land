//! # LibraryStore::Test::Derived::collect_removes_orphans: Collect removes orphan metadata and retired tables

#[test]
fn Fn() {

	let Store = crate::Support::Shared::Scratch::Fn("derived-collect");

	let Valid = Row::DerivedRowType {
		Kind:Kind::DerivedKindEnum::CrossLanguage,

		Key:String::from("Sample"),

		Values:vec![Column::DerivedColumn {
			Name:String::from("Contract"),

			Value:Value::DerivedValueEnum::Text(String::from("Sample")),
		}],

		Provenance:String::from("Test.Derived"),

		Source_Digest:String::new(),
	};

	Publish::Fn(&Store, &[Valid.clone()]).expect("publishes");

	// Write an orphan metadata row, its digest and a retired Derived table.
	{
		let DB = redb::Database::open(&Store).expect("opens");

		let Write = DB.begin_write().expect("begins");

		{
			let Metadata:redb::TableDefinition<
				'static,

				&'static str,

				&'static [u8],

			> = redb::TableDefinition::new("Metadata");

			let mut Table = Write.open_table(Metadata).expect("opens");

			Table
				.insert(
					"Metadata/derived/RetiredKind",

					b"{\"Schema\":\"Land.Derived.RetiredKind/1\"}".as_slice(),
				)
				.expect("writes");

			Table
				.insert(
					"Metadata/derived/RetiredKind/digest",

					b"\"00\"".as_slice(),
				)
				.expect("writes");
		}

		{
			let Retired:redb::TableDefinition<
				'static,

				&'static str,

				&'static [u8],

			> = redb::TableDefinition::new("DerivedRetiredKind");

			let mut Table = Write.open_table(Retired).expect("opens");

			Table.insert("row", b"value".as_slice()).expect("writes");
		}

		Write.commit().expect("commits");
	}

	let Issues = Audit::Fn(&Store).expect("audits");

	assert!(
		Issues.iter().any(|Each| Each.contains("orphan metadata")),

		"audit reports orphan metadata: {Issues:?}"
	);

	assert!(
		Issues.iter().any(|Each| Each.contains("orphan derived table")),

		"audit reports the retired table: {Issues:?}"
	);

	let Outcome = Collect::Fn(&Store).expect("collects");

	assert_eq!(Outcome.Metadata_Removed, 2);

	assert_eq!(Outcome.Tables_Dropped, 1);

	assert!(Audit::Fn(&Store).expect("audits clean").is_empty());

	// The registered kind is untouched.
	assert_eq!(
		Read::Fn(&Store, Kind::DerivedKindEnum::CrossLanguage).expect("reads"),

		vec![Valid]
	);

	let Absent = crate::Support::Shared::Scratch::Fn("derived-collect-absent");

	assert!(Collect::Fn(&Absent).is_err());

	let _ = std::fs::remove_file(&Store);
}

use LibraryStore::Derived::{
	Audit,
	Collect,
	Column,
	Kind,
	Publish,
	Read,
	Row,
	Value,
};
