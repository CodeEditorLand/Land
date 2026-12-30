//! # LibraryStore::Test::Derived::view_builds_in_memory: pure BTreeMap extraction from typed rows

#[test]
fn Fn() {

	let Rows = vec![
		Row::Type {
			Kind:Kind::Enum::ConfigurationModel,

			Key:String::from("editor.fontSize"),

			Values:vec![
				Column::Type {
					Name:String::from("Type"),

					Value:Value::Enum::Text(String::from("number")),
				},

				Column::Type {
					Name:String::from("Scope"),

					Value:Value::Enum::TextList(vec![
						String::from("user"),

						String::from("workspace"),
					]),
				},
			],

			Provenance:String::from("Test.Derived"),

			Source_Digest:String::new(),
		},

		Row::Type {
			Kind:Kind::Enum::ConfigurationModel,

			Key:String::from("editor.tabSize"),

			Values:vec![Column::Type {
				Name:String::from("Type"),

				Value:Value::Enum::Text(String::from("number")),
			}],

			Provenance:String::from("Test.Derived"),

			Source_Digest:String::new(),
		},
	];

	let View = LibraryStore::Derived::View::From_Rows(&Rows);

	assert!(!View.Is_Empty());

	assert_eq!(View.Kinds(), vec![Kind::Enum::ConfigurationModel]);

	assert_eq!(View.Len(Kind::Enum::ConfigurationModel), 2);

	assert_eq!(View.Len(Kind::Enum::DecisionPolicy), 0);

	assert_eq!(
		View.Rows(Kind::Enum::ConfigurationModel)
			.iter()
			.map(|Row| Row.Key.as_str())
			.collect::<Vec<_>>(),

		vec!["editor.fontSize", "editor.tabSize"]
	);

	assert_eq!(
		View.Get(Kind::Enum::ConfigurationModel, "editor.tabSize")
			.map(|Row| Row.Key.as_str()),

		Some("editor.tabSize")
	);

	assert!(
		View.Get(Kind::Enum::ConfigurationModel, "editor.absent").is_none()
	);

	let By_Type = View.Index(Kind::Enum::ConfigurationModel, "Type");

	assert_eq!(By_Type.get("number").map(|Each| Each.len()), Some(2));

	let By_Scope = View.Index(Kind::Enum::ConfigurationModel, "Scope");

	assert_eq!(By_Scope.get("user").map(|Each| Each.len()), Some(1));

	assert_eq!(By_Scope.get("workspace").map(|Each| Each.len()), Some(1));

	let Empty = LibraryStore::Derived::View::From_Rows(&[]);

	assert!(Empty.Is_Empty());

	assert!(Empty.Kinds().is_empty());

	assert!(Empty.Rows(Kind::Enum::CrossLanguage).is_empty());
}

use LibraryStore::Derived::{Column, Kind, Row, Value};
