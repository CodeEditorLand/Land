//! # LibraryStore::Test::Derived::publish_parallel_determinism: parallel encode keeps kind-order errors and idempotent rows

#[test]
fn Fn() {
	let Store = crate::Support::Shared::Scratch::Fn("derived-parallel-publish");

	let Policy = |Key: &str| {
		Row::DerivedRowType {
			Kind: Kind::DerivedKindEnum::DecisionPolicy,

			Key: Key.to_string(),

			Values: vec![Column::DerivedColumn {
				Name: String::from("Kind"),

				Value: Value::DerivedValueEnum::Text(String::from("Test")),
			}],

			Provenance: String::from("Test.Derived"),

			Source_Digest: String::new(),
		}
	};

	let Cross = |Key: &str, Columns: Vec<Column::DerivedColumn>| {
		Row::DerivedRowType {
			Kind: Kind::DerivedKindEnum::CrossLanguage,

			Key: Key.to_string(),

			Values: Columns,

			Provenance: String::from("Test.Derived"),

			Source_Digest: String::new(),
		}
	};

	let Valid_Columns = || {
		vec![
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
		]
	};

	// Three kinds encode concurrently; the published count and rows match a
	// full replace and a second publish is idempotent.
	let First = vec![Policy("policy"), Cross("dto", Valid_Columns())];

	assert_eq!(Publish::Fn(&Store, &First).expect("publishes"), 2);

	assert_eq!(
		Read::Fn(&Store, Kind::DerivedKindEnum::CrossLanguage)
			.expect("reads cross"),
		vec![Cross("dto", Valid_Columns())]
	);

	assert_eq!(Publish::Fn(&Store, &First).expect("republishes"), 2);

	// Negative control: DecisionPolicy (first in kind order) has a duplicate
	// key while CrossLanguage (later in kind order) has an undeclared column.
	// The parallel encode must still report the first failure in kind order,
	// deterministically, and the refused publish must leave stored rows alone.
	let mut Undeclared = Valid_Columns();

	Undeclared.push(Column::DerivedColumn {
		Name: String::from("Owner"),

		Value: Value::DerivedValueEnum::Text(String::from("Sky")),
	});

	let Invalid =
		vec![Cross("bad", Undeclared), Policy("same"), Policy("same")];

	let First_Error = Publish::Fn(&Store, &Invalid)
		.expect_err("refuses the invalid multi-kind publish");

	assert!(
		First_Error.contains("duplicate key")
			&& First_Error.contains("DecisionPolicy"),
		"the first failure in kind order wins: {First_Error}"
	);

	let Second_Error = Publish::Fn(&Store, &Invalid)
		.expect_err("refuses the invalid multi-kind publish again");

	assert_eq!(First_Error, Second_Error, "refusal is deterministic");

	assert_eq!(
		Read::Fn(&Store, Kind::DerivedKindEnum::CrossLanguage)
			.expect("reads cross"),
		vec![Cross("dto", Valid_Columns())],
		"refused publish leaves the stored kind untouched"
	);

	assert_eq!(
		Read::Fn(&Store, Kind::DerivedKindEnum::DecisionPolicy)
			.expect("reads policy"),
		vec![Policy("policy")]
	);

	let _ = std::fs::remove_file(&Store);
}

use LibraryStore::Derived::{Column, Kind, Publish, Read, Row, Value};
