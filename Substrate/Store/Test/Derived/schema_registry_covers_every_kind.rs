//! # LibraryStore::Test::Derived::schema_registry_covers_every_kind: the closed derived schema registry

#[test]
fn Fn() {

	let Declarations = Schema::All::Fn();

	assert_eq!(Declarations.len(), Kind::All().len());

	for Each_Kind in Kind::All() {
		let Declared = Schema::For::Fn(Each_Kind);

		assert_eq!(Declared.Kind, Each_Kind);

		assert!(
			!Declared.Producer.is_empty(),

			"{} declares its producer",

			Each_Kind.Name()
		);

		assert!(Declared.Version >= 1);

		assert_eq!(
			Declared.Tag(),

			format!("Land.Derived.{}/{}", Each_Kind.Name(), Declared.Version)
		);

		assert_eq!(Each_Kind.Schema(), Declared.Tag());

		assert_eq!(Each_Kind.Version(), Declared.Version);

		assert!(
			!Declared.Columns.is_empty(),

			"{} declares columns",

			Each_Kind.Name()
		);

		let mut Seen:std::collections::BTreeSet<&str> =
			std::collections::BTreeSet::new();

		for Each_Column in Declared.Columns {
			assert!(
				Seen.insert(Each_Column.Name),

				"{} repeats column {}",

				Each_Kind.Name(),

				Each_Column.Name
			);

			assert!(!Each_Column.Shapes.is_empty());
		}
	}

	// A row with declared columns validates.
	let Valid = Row::Type {
		Kind:Kind::Enum::CrossLanguage,

		Key:String::from("Sample"),

		Values:vec![
			Column::Type {
				Name:String::from("Contract"),

				Value:Value::Enum::Text(String::from("Sample")),
			},

			Column::Type {
				Name:String::from("Fields"),

				Value:Value::Enum::TextList(vec![String::from("id:string")]),
			},
		],

		Provenance:String::from("Test.Derived"),

		Source_Digest:String::new(),
	};

	Schema::Validate::Fn(&Valid).expect("declared columns validate");

	// An undeclared column is refused by name.
	let mut Undeclared = Valid.clone();

	Undeclared.Values.push(Column::Type {
		Name:String::from("Owner"),

		Value:Value::Enum::Text(String::from("Sky")),
	});

	let Problem =
		Schema::Validate::Fn(&Undeclared).expect_err("undeclared refused");

	assert!(Problem.contains("undeclared column"), "problem was: {Problem}");

	// A wrong value shape is refused by name.
	let mut Wrong_Shape = Valid.clone();

	Wrong_Shape.Values[0].Value = Value::Enum::Flag(true);

	let Problem =
		Schema::Validate::Fn(&Wrong_Shape).expect_err("wrong shape refused");

	assert!(Problem.contains("shape"), "problem was: {Problem}");

	// FeatureGraph::Reactor is declared text on feature rows and flag on
	// profile rows; both shapes validate.
	for Shape in
		[Value::Enum::Text(String::from("Reactor")), Value::Enum::Flag(true)]
	{
		let Row = Row::Type {
			Kind:Kind::Enum::FeatureGraph,

			Key:String::from("Feature/Mountain::Sample"),

			Values:vec![Column::Type {
				Name:String::from("Reactor"),

				Value:Shape,
			}],

			Provenance:String::from("Test.Derived"),

			Source_Digest:String::new(),
		};

		Schema::Validate::Fn(&Row).expect("Reactor accepts text and flag");
	}
}

use LibraryStore::Derived::{Column, Kind, Row, Schema, Value};
