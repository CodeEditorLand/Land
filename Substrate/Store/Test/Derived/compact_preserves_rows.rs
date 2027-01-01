//! # LibraryStore::Test::Derived::compact_preserves_rows: compaction reclaims pages without changing rows

fn Make(Index: usize) -> Row::DerivedRowType {
	Row::DerivedRowType {
		Kind: Kind::DerivedKindEnum::DecisionPolicy,

		Key: format!("Row/{Index:03}"),

		Values: vec![
			Column::DerivedColumn {
				Name: String::from("Kind"),

				Value: Value::DerivedValueEnum::Text(String::from(
					"OperationClass",
				)),
			},
			Column::DerivedColumn {
				Name: String::from("Key"),

				Value: Value::DerivedValueEnum::Text(format!("Row/{Index:03}")),
			},
			Column::DerivedColumn {
				Name: String::from("Value"),

				Value: Value::DerivedValueEnum::Text(format!(
					"TimeoutMs={Index:04}{}",
					"x".repeat(1024)
				)),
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
	let Store = crate::Support::Shared::Scratch::Fn("derived-compact");

	let Many: Vec<Row::DerivedRowType> = (0..64).map(Make).collect();

	Publish::Fn(&Store, &Many).expect("publishes many");

	let Few = vec![Make(100), Make(101)];

	Replace::Fn(&Store, Kind::DerivedKindEnum::DecisionPolicy, &Few)
		.expect("replaces");

	let Policy = Compact::Policy::CompactPolicy {
		Minimum_Reclaimable_Bytes: 1,

		Minimum_Free_Basis_Points: 1,

		Maximum_Write_Amplification_Basis_Points: u32::MAX,
	};

	let Outcome = Compact::Schedule::Fn(&Store, "derived-test", &Policy)
		.expect("compacts");

	assert!(Outcome.Compacted);

	assert!(Outcome.Reclaimed_Bytes > 0);

	assert_eq!(
		Read::Fn(&Store, Kind::DerivedKindEnum::DecisionPolicy).expect("reads"),
		Few
	);

	assert!(Audit::Fn(&Store).expect("audits clean").is_empty());

	let Absent = crate::Support::Shared::Scratch::Fn("derived-compact-absent");

	assert!(Compact::Fn(&Absent).is_err());

	let _ = std::fs::remove_file(&Store);
}

use LibraryStore::Derived::{
	Audit,
	Column,
	Compact,
	Kind,
	Publish,
	Read,
	Replace,
	Row,
	Value,
};
