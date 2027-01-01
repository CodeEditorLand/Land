//! # LibraryStore::Test::Derived::audit_reports_schema_drift: Audit reports derived and family schema drift

#[test]
fn Fn() {

	let Store = crate::Support::Shared::Scratch::Fn("derived-audit-drift");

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

	Publish::Fn(&Store, &[Valid]).expect("publishes");

	// A family projection metadata row with a stale schema is reported.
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
					"Metadata/views",

					b"{\"Schema\":\"Land.Knowledge.View/v0\",\"Scope\":\"global\"}"
						.as_slice(),
				)
				.expect("writes");
		}

		Write.commit().expect("commits");
	}

	let Issues = Audit::Fn(&Store).expect("audits");

	assert!(
		Issues.iter().any(|Each| Each.contains("family `View` schema drift")),

		"audit reports family drift: {Issues:?}"
	);

	// A derived metadata row whose schema is ahead of the declared version is
	// reported by Audit and refused by Read.
	let Original = {
		let DB = redb::Database::open(&Store).expect("opens");

		let Read_Tx = DB.begin_read().expect("begins");

		let Table = Read_Tx
			.open_table(
				Tabular::Storage::Table::Foundation::Identity::Metadata::Const,
			)
			.expect("opens");

		let Bytes = Table
			.get("Metadata/derived/CrossLanguage")
			.expect("gets")
			.expect("row")
			.value()
			.to_vec();

		Bytes
	};

	let mut Ahead:serde_json::Value =
		LibraryStore::Foundation::Metadata::Decode(&Original).expect("decodes");

	Ahead["Schema"] =
		serde_json::Value::String(String::from("Land.Derived.CrossLanguage/9"));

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
					"Metadata/derived/CrossLanguage",

					serde_json::to_vec(&Ahead).expect("encodes").as_slice(),
				)
				.expect("writes");
		}

		Write.commit().expect("commits");
	}

	let Problem = Read::Fn(&Store, Kind::DerivedKindEnum::CrossLanguage)
		.expect_err("newer schema refused");

	assert!(Problem.contains("newer"), "problem was: {Problem}");

	let Issues = Audit::Fn(&Store).expect("audits");

	assert!(
		Issues.iter().any(|Each| Each.contains("schema drift")),

		"audit reports derived schema drift"
	);

	// The per-kind audit runs concurrently on native targets; repeated and
	// concurrent calls must return the identical ordered report.
	assert_eq!(Audit::Fn(&Store).expect("repeated audit"), Issues);

	let Handles:Vec<_> = (0..4)
		.map(|_| {
			let Store = Store.clone();

			std::thread::spawn(move || {
				Audit::Fn(&Store).expect("concurrent audit")
			})
		})
		.collect();

	for Handle in Handles {
		assert_eq!(
			Handle.join().expect("audit worker"),

			Issues,

			"concurrent audit equals the sequential report"
		);
	}

	let _ = std::fs::remove_file(&Store);
}

use redb::{ReadableDatabase, ReadableTable};

use LibraryStore::Derived::{Audit, Column, Kind, Publish, Read, Row, Value};
