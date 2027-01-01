//! # LibraryStore::Test::Derived::functionality_registry_round_trip: FunctionalityRegistry rows persist canonically and publish idempotently
//!
//! ## Contract
//!
//! - `Kind::FunctionalityRegistry` MUST declare the v2 schema (`Producer
//!   Maintain.Functionality`, canonical slot set and descriptors) and its
//!   `DerivedFunctionalityRegistry` table.
//! - A canonical row built through `DerivedRowType::From_Slots` MUST carry
//!   `NoticeID`/Status/ `Origin.Generator` plus the declared Body columns,
//!   validate against the declaration, and round-trip through
//!   `Codec::Encode`/`Decode`.
//! - Publishing the same FunctionalityRegistry rows twice MUST leave the stored
//!   rows and sealed metadata bytes identical (publish idempotence); an empty
//!   `Replace` clears the kind.
//! - Negative controls: a canonical `NoticeID` disagreeing with the key, an
//!   undeclared column and a wrong value shape are refused.

#[test]
fn Fn() {
	let Store =
		crate::Support::Shared::Scratch::Fn("derived-functionality-registry");

	let Kind_Value = Kind::DerivedKindEnum::FunctionalityRegistry;

	let Declaration = Schema::For::Fn(Kind_Value);

	assert_eq!(Declaration.Producer, "Maintain.Functionality");

	assert_eq!(Declaration.Version, 2);

	assert_eq!(Declaration.Tag(), "Land.Derived.FunctionalityRegistry/2");

	assert!(!Declaration.Slot_Descriptors().is_empty());

	let Slots = Schema::All::Slot_Set(Kind_Value);

	for Required in [
		Carrier::Slot::Enum::Identity,
		Carrier::Slot::Enum::Body,
		Carrier::Slot::Enum::Status,
		Carrier::Slot::Enum::Origin,
	] {
		assert!(
			Slots.contains(&Required),
			"FunctionalityRegistry declares {Required:?}"
		);
	}

	let Rows = vec![
		Functionality_Row("Functionality:A", 2),
		Functionality_Row("Functionality:B", 1),
	];

	for Row in &Rows {
		Schema::Validate::Fn(Row).expect("declared schema");

		Row.Validate().expect("canonical row validates");

		assert_eq!(Row.Column_Text("NoticeID"), Row.Key);

		assert_eq!(Row.Column_Text("Status"), "Declared");

		assert_eq!(
			Row.Column_Text("Origin.Generator"),
			"Maintain.Functionality@Land.FunctionalityRegistry/1"
		);

		let Encoded = Codec::Encode(Row).expect("encodes");

		assert_eq!(Codec::Decode(&Encoded).expect("decodes"), *Row);
	}

	let _ = Publish::Fn(&Store, &Rows).expect("publishes");

	let First_Metadata = Metadata_Bytes(&Store);

	let First = Read::Fn(&Store, Kind_Value).expect("reads");

	assert_eq!(First, Rows);

	// Publishing the identical rows is write-if-changed and idempotent.
	let Count = Publish::Fn(&Store, &Rows).expect("publishes again");

	assert_eq!(Count, Rows.len());

	assert_eq!(
		Metadata_Bytes(&Store),
		First_Metadata,
		"repeat publish keeps the sealed metadata bytes"
	);

	assert_eq!(Read::Fn(&Store, Kind_Value).expect("reads again"), Rows);

	// An empty replace clears the kind; publishing again restores it.
	Replace::Fn(&Store, Kind_Value, &[]).expect("clears kind");

	assert!(Read::Fn(&Store, Kind_Value).expect("reads empty").is_empty());

	Publish::Fn(&Store, &Rows).expect("restores rows");

	assert_eq!(Read::Fn(&Store, Kind_Value).expect("reads restored"), Rows);

	// Negative controls: canonical key disagreement, undeclared column and
	// wrong shape.
	let mut Bad_NoticeID = Rows[0].clone();

	for Column in &mut Bad_NoticeID.Values {
		if Column.Name == "NoticeID" {
			Column.Value = Value::DerivedValueEnum::Text(String::from(
				"Functionality:Other",
			));
		}
	}

	assert!(
		Bad_NoticeID.Validate().is_err(),
		"NoticeID disagreeing with key is refused"
	);

	assert!(Publish::Fn(&Store, &[Bad_NoticeID]).is_err());

	let mut Undeclared = Rows[0].clone();

	Undeclared.Values.push(Column::DerivedColumn {
		Name: String::from("Undeclared"),
		Value: Value::DerivedValueEnum::Text(String::from("x")),
	});

	assert!(Publish::Fn(&Store, &[Undeclared]).is_err());

	let mut Wrong_Shape = Rows[0].clone();

	for Column in &mut Wrong_Shape.Values {
		if Column.Name == "Weight" {
			Column.Value = Value::DerivedValueEnum::Text(String::from("many"));
		}
	}

	assert!(Publish::Fn(&Store, &[Wrong_Shape]).is_err());

	assert_eq!(
		Read::Fn(&Store, Kind_Value).expect("prior rows stay intact"),
		Rows
	);

	let _ = std::fs::remove_file(&Store);
}

fn Functionality_Row(ID: &str, Weight: u64) -> Row::DerivedRowType {
	Row::DerivedRowType::From_Slots(
		Kind::DerivedKindEnum::FunctionalityRegistry,
		ID.to_string(),
		vec![
			Text("ID", ID),
			Text("Name", "Probe"),
			Text("Family", "Validator"),
			Text("Plane", "Build"),
			Text("Owner", "Maintain"),
			Text("Primitive", "Validator"),
			Text("Source", "Element/Maintain/Configuration/Source/Registry.rs"),
			Text("Generation", "Declared"),
			Text("State", "Implemented"),
			List("Capabilities", &[String::from("Contain")]),
			Unsigned("Weight", Weight),
			Text("Evidence", "registry-anchor"),
			Text("Surface", ""),
		],
		String::from("Maintain.Functionality@Land.FunctionalityRegistry/1"),
		String::new(),
	)
}

fn Metadata_Bytes(Store: &std::path::Path) -> Vec<u8> {
	let DB = redb::Database::open(Store).expect("opens");

	let Read_Tx = DB.begin_read().expect("begins");

	let Table = Read_Tx
		.open_table(
			Tabular::Storage::Table::Foundation::Identity::Metadata::Const,
		)
		.expect("opens metadata");

	Table
		.get("Metadata/derived/FunctionalityRegistry")
		.expect("gets metadata")
		.expect("metadata row")
		.value()
		.to_vec()
}

fn Text(Name: &str, Value: &str) -> Column::DerivedColumn {
	Column::DerivedColumn {
		Name: Name.to_string(),

		Value: Value::DerivedValueEnum::Text(Value.to_string()),
	}
}

fn Unsigned(Name: &str, Value: u64) -> Column::DerivedColumn {
	Column::DerivedColumn {
		Name: Name.to_string(),

		Value: Value::DerivedValueEnum::Unsigned(Value),
	}
}

fn List(Name: &str, Items: &[String]) -> Column::DerivedColumn {
	Column::DerivedColumn {
		Name: Name.to_string(),

		Value: Value::DerivedValueEnum::TextList(Items.to_vec()),
	}
}

use LibraryStore::Derived::{
	Codec,
	Column,
	Kind,
	Publish,
	Read,
	Replace,
	Row,
	Schema,
	Value,
};
