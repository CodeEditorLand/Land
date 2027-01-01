//! # LibraryStore::Test::Derived::replaces_and_refuses: replacement drops stale keys; bad publishes are refused

#[test]
fn Fn() {
	let Store = crate::Support::Shared::Scratch::Fn("derived-replace");

	let Make = |Kind: Kind::DerivedKindEnum, Key: &str| {
		Row::DerivedRowType {
			Kind,

			Key: Key.to_string(),

			Values: vec![Column::DerivedColumn {
				Name: String::from("Kind"),

				Value: Value::DerivedValueEnum::Text(String::from("Test")),
			}],

			Provenance: String::from("Test.Derived"),

			Source_Digest: String::new(),
		}
	};

	let First = vec![
		Make(Kind::DerivedKindEnum::DecisionPolicy, "one"),
		Make(Kind::DerivedKindEnum::DecisionPolicy, "two"),
		Make(Kind::DerivedKindEnum::CrossLanguage, "dto"),
	];

	assert_eq!(
		LibraryStore::Derived::Publish::Fn(&Store, &First).expect("publishes"),
		3
	);

	// Replacing one kind leaves the other kind alone.
	let Second = vec![Make(Kind::DerivedKindEnum::DecisionPolicy, "three")];

	assert_eq!(
		LibraryStore::Derived::Replace::Fn(
			&Store,
			Kind::DerivedKindEnum::DecisionPolicy,
			&Second
		)
		.expect("replaces"),
		1
	);

	let Read = LibraryStore::Derived::Read::Fn(
		&Store,
		Kind::DerivedKindEnum::DecisionPolicy,
	)
	.expect("reads");

	assert_eq!(Read.len(), 1);

	assert_eq!(Read[0].Key, "three");

	let Cross = LibraryStore::Derived::Read::Fn(
		&Store,
		Kind::DerivedKindEnum::CrossLanguage,
	)
	.expect("reads cross-language");

	assert_eq!(Cross.len(), 1);

	// An empty set clears the kind and keeps zero-row metadata.
	assert_eq!(
		LibraryStore::Derived::Replace::Fn(
			&Store,
			Kind::DerivedKindEnum::DecisionPolicy,
			&[]
		)
		.expect("clears"),
		0
	);

	assert!(
		LibraryStore::Derived::Read::Fn(
			&Store,
			Kind::DerivedKindEnum::DecisionPolicy
		)
		.expect("reads empty")
		.is_empty()
	);

	// Duplicate keys in one publish are refused.
	let Duplicate = vec![
		Make(Kind::DerivedKindEnum::DecisionPolicy, "same"),
		Make(Kind::DerivedKindEnum::DecisionPolicy, "same"),
	];

	assert!(LibraryStore::Derived::Publish::Fn(&Store, &Duplicate).is_err());

	// A row of another kind is refused by Replace.
	assert!(
		LibraryStore::Derived::Replace::Fn(
			&Store,
			Kind::DerivedKindEnum::StateAuthority,
			&[Make(Kind::DerivedKindEnum::DecisionPolicy, "wrong")]
		)
		.is_err()
	);

	// The refused calls did not change the stored cross-language row.
	assert_eq!(
		LibraryStore::Derived::Read::Fn(
			&Store,
			Kind::DerivedKindEnum::CrossLanguage
		)
		.expect("reads cross-language")
		.len(),
		1
	);

	assert_eq!(
		LibraryStore::Derived::Publish::Fn(&Store, &[]).expect("empty publish"),
		0
	);

	let _ = std::fs::remove_file(&Store);
}

use LibraryStore::Derived::{Column, Kind, Row, Value};
