//! # LibraryStore::Test::Derived::compact_preserves_rows: compaction reclaims pages without changing rows

fn Make(Index:usize) -> Row::Type {
	Row::Type {
		Kind:Kind::Enum::DecisionPolicy,

		Key:format!("Row/{Index:03}"),

		Values:vec![
			Column::Type {
				Name:String::from("Kind"),

				Value:Value::Enum::Text(String::from("OperationClass")),
			},
			Column::Type {
				Name:String::from("Key"),

				Value:Value::Enum::Text(format!("Row/{Index:03}")),
			},
			Column::Type {
				Name:String::from("Value"),

				Value:Value::Enum::Text(format!(
					"TimeoutMs={Index:04}{}",
					"x".repeat(1024)
				)),
			},
			Column::Type {
				Name:String::from("Reason"),

				Value:Value::Enum::Text(String::from("sample")),
			},
		],

		Provenance:String::from("Test.Derived"),

		Source_Digest:String::new(),
	}
}

#[test]
fn Fn() {
	let Store = crate::Support::Shared::Scratch::Fn("derived-compact");

	let Many:Vec<Row::Type> = (0..64).map(Make).collect();

	Publish::Fn(&Store, &Many).expect("publishes many");

	let Few = vec![Make(100), Make(101)];

	Replace::Fn(&Store, Kind::Enum::DecisionPolicy, &Few).expect("replaces");

	let Policy = Compact::Policy::Struct {
		Minimum_Reclaimable_Bytes:1,

		Minimum_Free_Basis_Points:1,

		Maximum_Write_Amplification_Basis_Points:u32::MAX,
	};

	let Outcome = Compact::Schedule::Fn(&Store, "derived-test", &Policy)
		.expect("compacts");

	assert!(Outcome.Compacted);

	assert!(Outcome.Reclaimed_Bytes > 0);

	assert_eq!(
		Read::Fn(&Store, Kind::Enum::DecisionPolicy).expect("reads"),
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
