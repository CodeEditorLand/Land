//! # LibraryStore::Test::Derived::repair_reseals_metadata: Repair rebuilds missing metadata and removes orphans

#[test]
fn Fn() {
	let Store = crate::Support::Shared::Scratch::Fn("derived-repair");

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

	Publish::Fn(&Store, &[Valid.clone()]).expect("publishes");

	// Remove both metadata rows; the rows are the source of truth for Repair.
	{
		let DB = redb::Database::open(&Store).expect("opens");

		let Write = DB.begin_write().expect("begins");

		{
			let Metadata: redb::TableDefinition<
				'static,
				&'static str,
				&'static [u8],
			> = redb::TableDefinition::new("Metadata");

			let mut Table = Write.open_table(Metadata).expect("opens");

			Table.remove("Metadata/derived/CrossLanguage").expect("removes");

			Table
				.remove("Metadata/derived/CrossLanguage/digest")
				.expect("removes");
		}

		Write.commit().expect("commits");
	}

	let Problem = Read::Fn(&Store, Kind::DerivedKindEnum::CrossLanguage)
		.expect_err("missing metadata refused");

	assert!(Problem.contains("metadata"), "problem was: {Problem}");

	assert!(
		Audit::Fn(&Store)
			.expect("audits")
			.iter()
			.any(|Each| Each.contains("without")),
		"audit reports rows without metadata"
	);

	let Outcome = Repair::Fn(&Store).expect("repairs");

	assert!(Outcome.Integrity_Clean, "healthy file passes the integrity check");

	assert!(Outcome.Kinds_Sealed >= 1);

	assert_eq!(
		Read::Fn(&Store, Kind::DerivedKindEnum::CrossLanguage).expect("reads"),
		vec![Valid]
	);

	assert!(Audit::Fn(&Store).expect("audits clean").is_empty());

	// Orphan metadata of an unregistered kind is removed by Repair.
	{
		let DB = redb::Database::open(&Store).expect("opens");

		let Write = DB.begin_write().expect("begins");

		{
			let Metadata: redb::TableDefinition<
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

		Write.commit().expect("commits");
	}

	let Outcome = Repair::Fn(&Store).expect("repairs orphans");

	assert_eq!(Outcome.Metadata_Removed, 2);

	assert!(Audit::Fn(&Store).expect("audits clean").is_empty());

	// An absent store cannot be repaired.
	let Absent = crate::Support::Shared::Scratch::Fn("derived-repair-absent");

	assert!(Repair::Fn(&Absent).is_err());

	let _ = std::fs::remove_file(&Store);
}

use LibraryStore::Derived::{
	Audit,
	Column,
	Kind,
	Publish,
	Read,
	Repair,
	Row,
	Value,
};
