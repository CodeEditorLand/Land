//! # LibraryStore::Test::Derived::replaces_and_refuses: replacement drops stale keys; bad publishes are refused

#[test]
fn Fn() {

	let Store = crate::Support::Shared::Scratch::Fn("derived-replace");

	let Make = |Kind:Kind::Enum, Key:&str| {
		Row::Type {
			Kind,

			Key:Key.to_string(),

			Values:vec![Column::Type {
				Name:String::from("Kind"),

				Value:Value::Enum::Text(String::from("Test")),
			}],

			Provenance:String::from("Test.Derived"),

			Source_Digest:String::new(),
		}
	};

	let First = vec![
		Make(Kind::Enum::DecisionPolicy, "one"),

		Make(Kind::Enum::DecisionPolicy, "two"),

		Make(Kind::Enum::CrossLanguage, "dto"),
	];

	assert_eq!(
		LibraryStore::Derived::Publish::Fn(&Store, &First).expect("publishes"),

		3
	);

	// Replacing one kind leaves the other kind alone.
	let Second = vec![Make(Kind::Enum::DecisionPolicy, "three")];

	assert_eq!(
		LibraryStore::Derived::Replace::Fn(
			&Store,

			Kind::Enum::DecisionPolicy,

			&Second
		)
		.expect("replaces"),

		1
	);

	let Read =
		LibraryStore::Derived::Read::Fn(&Store, Kind::Enum::DecisionPolicy)
			.expect("reads");

	assert_eq!(Read.len(), 1);

	assert_eq!(Read[0].Key, "three");

	let Cross =
		LibraryStore::Derived::Read::Fn(&Store, Kind::Enum::CrossLanguage)
			.expect("reads cross-language");

	assert_eq!(Cross.len(), 1);

	// An empty set clears the kind and keeps zero-row metadata.
	assert_eq!(
		LibraryStore::Derived::Replace::Fn(
			&Store,

			Kind::Enum::DecisionPolicy,

			&[]
		)
		.expect("clears"),

		0
	);

	assert!(
		LibraryStore::Derived::Read::Fn(&Store, Kind::Enum::DecisionPolicy)
			.expect("reads empty")
			.is_empty()
	);

	// Duplicate keys in one publish are refused.
	let Duplicate = vec![
		Make(Kind::Enum::DecisionPolicy, "same"),

		Make(Kind::Enum::DecisionPolicy, "same"),
	];

	assert!(LibraryStore::Derived::Publish::Fn(&Store, &Duplicate).is_err());

	// A row of another kind is refused by Replace.
	assert!(
		LibraryStore::Derived::Replace::Fn(
			&Store,

			Kind::Enum::StateAuthority,

			&[Make(Kind::Enum::DecisionPolicy, "wrong")]
		)
		.is_err()
	);

	// The refused calls did not change the stored cross-language row.
	assert_eq!(
		LibraryStore::Derived::Read::Fn(&Store, Kind::Enum::CrossLanguage)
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
