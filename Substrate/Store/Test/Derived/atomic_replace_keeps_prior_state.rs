//! # LibraryStore::Test::Derived::atomic_replace_keeps_prior_state: a refused replace leaves rows and metadata intact

fn Make(Key: &str) -> Row::DerivedRowType {
	Row::DerivedRowType {
		Kind: Kind::DerivedKindEnum::DecisionPolicy,

		Key: Key.to_string(),

		Values: vec![
			Column::DerivedColumn {
				Name: String::from("Kind"),

				Value: Value::DerivedValueEnum::Text(String::from(
					"OperationClass",
				)),
			},
			Column::DerivedColumn {
				Name: String::from("Key"),

				Value: Value::DerivedValueEnum::Text(Key.to_string()),
			},
			Column::DerivedColumn {
				Name: String::from("Reason"),

				Value: Value::DerivedValueEnum::Text(String::from("sample")),
			},
		],

		Provenance: String::from("Test.Derived"),

		Source_Digest: String::new(),
	}
}

#[test]
fn Fn() {
	let Store = crate::Support::Shared::Scratch::Fn("derived-atomic");

	let First = vec![Make("one"), Make("two")];

	Publish::Fn(&Store, &First).expect("publishes");

	let Before = {
		let DB = redb::Database::open(&Store).expect("opens");

		let Read_Tx = DB.begin_read().expect("begins");

		let Table = Read_Tx
			.open_table(
				Tabular::Storage::Table::Foundation::Identity::Metadata::Const,
			)
			.expect("opens");

		let Bytes = Table
			.get("Metadata/derived/DecisionPolicy")
			.expect("gets")
			.expect("row")
			.value()
			.to_vec();

		Bytes
	};

	// A replace with an undeclared column is refused before the transaction.
	let mut Bad = Make("three");

	Bad.Values.push(Column::DerivedColumn {
		Name: String::from("Owner"),

		Value: Value::DerivedValueEnum::Text(String::from("Sky")),
	});

	assert!(
		Replace::Fn(&Store, Kind::DerivedKindEnum::DecisionPolicy, &[Bad])
			.is_err()
	);

	assert_eq!(
		Read::Fn(&Store, Kind::DerivedKindEnum::DecisionPolicy).expect("reads"),
		First
	);

	let After = {
		let DB = redb::Database::open(&Store).expect("opens");

		let Read_Tx = DB.begin_read().expect("begins");

		let Table = Read_Tx
			.open_table(
				Tabular::Storage::Table::Foundation::Identity::Metadata::Const,
			)
			.expect("opens");

		let Bytes = Table
			.get("Metadata/derived/DecisionPolicy")
			.expect("gets")
			.expect("row")
			.value()
			.to_vec();

		Bytes
	};

	assert_eq!(Before, After);

	// A duplicate key publish is refused before the transaction.
	assert!(Publish::Fn(&Store, &[Make("same"), Make("same")]).is_err());

	assert_eq!(
		Read::Fn(&Store, Kind::DerivedKindEnum::DecisionPolicy).expect("reads"),
		First
	);

	// Replacing with an empty set clears the table and seals zero-row metadata.
	assert_eq!(
		Replace::Fn(&Store, Kind::DerivedKindEnum::DecisionPolicy, &[])
			.expect("clears"),
		0
	);

	assert!(
		Read::Fn(&Store, Kind::DerivedKindEnum::DecisionPolicy)
			.expect("reads empty")
			.is_empty()
	);

	assert!(Audit::Fn(&Store).expect("audits clean").is_empty());

	let _ = std::fs::remove_file(&Store);
}

use redb::{ReadableDatabase, ReadableTable};
use LibraryStore::Derived::{
	Audit,
	Column,
	Kind,
	Publish,
	Read,
	Replace,
	Row,
	Value,
};
