//! # LibraryStore::Test::Derived::roundtrip: publish typed rows and read them back sorted

#[test]
fn Fn() {
	let Store = crate::Support::Shared::Scratch::Fn("derived-roundtrip");

	let Digest = "a".repeat(64);

	let Rows = vec![
		Row::DerivedRowType {
			Kind: Kind::DerivedKindEnum::DecisionPolicy,

			Key: String::from("z.method"),

			Values: vec![
				Column::DerivedColumn {
					Name: String::from("Kind"),

					Value: Value::DerivedValueEnum::Text(String::from(
						"OperationClass",
					)),
				},
				Column::DerivedColumn {
					Name: String::from("Key"),

					Value: Value::DerivedValueEnum::Text(String::from(
						"z.method",
					)),
				},
				Column::DerivedColumn {
					Name: String::from("Value"),

					Value: Value::DerivedValueEnum::Text(String::from(
						"TimeoutMs=1",
					)),
				},
				Column::DerivedColumn {
					Name: String::from("Reason"),

					Value: Value::DerivedValueEnum::Text(String::from(
						"sample",
					)),
				},
			],

			Provenance: String::from(
				"Maintain.DecisionPolicy@decision-policy/1",
			),

			Source_Digest: Digest.clone(),
		},
		Row::DerivedRowType {
			Kind: Kind::DerivedKindEnum::DecisionPolicy,

			Key: String::from("a.method"),

			Values: vec![
				Column::DerivedColumn {
					Name: String::from("Kind"),

					Value: Value::DerivedValueEnum::Text(String::from(
						"OperationClass",
					)),
				},
				Column::DerivedColumn {
					Name: String::from("Key"),

					Value: Value::DerivedValueEnum::Text(String::from(
						"a.method",
					)),
				},
				Column::DerivedColumn {
					Name: String::from("Value"),

					Value: Value::DerivedValueEnum::Text(String::from(
						"TimeoutMs=2;RetryMs=3",
					)),
				},
				Column::DerivedColumn {
					Name: String::from("Reason"),

					Value: Value::DerivedValueEnum::Text(String::from(
						"sample",
					)),
				},
			],

			Provenance: String::from(
				"Maintain.DecisionPolicy@decision-policy/1",
			),

			Source_Digest: String::new(),
		},
		Row::DerivedRowType {
			Kind: Kind::DerivedKindEnum::StateAuthority,

			Key: String::from("terminal"),

			Values: vec![Column::DerivedColumn {
				Name: String::from("Authority"),

				Value: Value::DerivedValueEnum::Text(String::from("Mountain")),
			}],

			Provenance: String::from(
				"Maintain.StateAuthority@state-authority/1",
			),

			Source_Digest: Digest.clone(),
		},
	];

	let Count =
		LibraryStore::Derived::Publish::Fn(&Store, &Rows).expect("publishes");

	assert_eq!(Count, 3);

	let Read = LibraryStore::Derived::Read::Fn(
		&Store,
		Kind::DerivedKindEnum::DecisionPolicy,
	)
	.expect("reads DecisionPolicy");

	assert_eq!(Read.len(), 2);

	assert_eq!(Read[0].Key, "a.method");

	assert_eq!(Read[1].Key, "z.method");

	assert_eq!(Read[0], Rows[1]);

	assert_eq!(Read[1], Rows[0]);

	let All = LibraryStore::Derived::Read::All::Fn(&Store).expect("reads all");

	assert_eq!(All.len(), 3);

	assert_eq!(All[0].Kind, Kind::DerivedKindEnum::DecisionPolicy);

	assert_eq!(All[2].Kind, Kind::DerivedKindEnum::StateAuthority);

	let View = LibraryStore::Derived::View::Fn(&Store).expect("builds view");

	assert_eq!(View.Len(Kind::DerivedKindEnum::DecisionPolicy), 2);

	assert_eq!(View.Len(Kind::DerivedKindEnum::StateAuthority), 1);

	assert_eq!(View.Len(Kind::DerivedKindEnum::CrossLanguage), 0);

	assert_eq!(
		View.Rows(Kind::DerivedKindEnum::DecisionPolicy)
			.iter()
			.map(|Row| Row.Key.as_str())
			.collect::<Vec<_>>(),
		vec!["a.method", "z.method"]
	);

	assert_eq!(
		View.Get(Kind::DerivedKindEnum::DecisionPolicy, "z.method")
			.map(|Row| Row.Key.as_str()),
		Some("z.method")
	);

	assert!(
		View.Get(Kind::DerivedKindEnum::DecisionPolicy, "absent").is_none()
	);

	let Indexed = View.Index(Kind::DerivedKindEnum::DecisionPolicy, "Kind");

	assert_eq!(Indexed.get("OperationClass").map(|Each| Each.len()), Some(2));

	let Listed = View.Index(Kind::DerivedKindEnum::StateAuthority, "Authority");

	assert_eq!(Listed.get("Mountain").map(|Each| Each.len()), Some(1));

	let _ = std::fs::remove_file(&Store);
}

use LibraryStore::Derived::{Column, Kind, Row, Value};
