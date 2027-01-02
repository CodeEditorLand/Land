//! # Tabular::Test::Codec::round_trips_typed_slots_and_refuses_corruption: round trips typed slots and refuses corruption

#[test]
fn Fn() {
	let Row = Codec::Row {
		Key: String::from("Row/1"),

		Slots: vec![
			Slot("Text", Codec::Value::Enum::Text(String::from("hello"))),
			Slot("Flag", Codec::Value::Enum::Flag(true)),
			Slot("Unsigned", Codec::Value::Enum::Unsigned(42)),
			Slot("Signed", Codec::Value::Enum::Signed(-7)),
			Slot(
				"List",
				Codec::Value::Enum::TextList(vec![
					String::from("a"),
					String::from("b"),
				]),
			),
			Slot(
				"Nested",
				Codec::Value::Enum::Struct(vec![Slot(
					"Inner",
					Codec::Value::Enum::Text(String::from("value")),
				)]),
			),
			Slot("Absent", Codec::Value::Enum::Null),
		],
	};

	let Bytes = Codec::Encode(&Row).expect("encode");

	assert_eq!(Codec::Decode(&Bytes).expect("decode"), Row);

	assert!(Codec::Decode(&Bytes[..Bytes.len() - 1]).is_err());

	let mut Trailing = Bytes.clone();

	Trailing.push(0);

	assert!(Codec::Decode(&Trailing).is_err());

	let mut Bad_Magic = Bytes.clone();

	Bad_Magic[0] = b'X';

	assert!(Codec::Decode(&Bad_Magic).is_err());

	let mut Unknown = Vec::new();

	Unknown.extend_from_slice(b"LTF1");

	Unknown.extend_from_slice(&1u32.to_le_bytes());

	Unknown.push(b'k');

	Unknown.extend_from_slice(&1u32.to_le_bytes());

	Unknown.extend_from_slice(&1u32.to_le_bytes());

	Unknown.push(b'x');

	Unknown.push(99);

	assert!(Codec::Decode(&Unknown).is_err());

	let External = serde_json::json!({
		"Absent": null,
		"Active": true,
		"Count": 3,
		"Delta": -2,
		"Name": "Example",
		"Nested": { "Inner": "value" },
		"Tags": ["a", "b"]
	});

	let Projected = Codec::From_Value("Row/2", &External).expect("from value");

	assert_eq!(Codec::To_Value(&Projected), External);

	let Other = Codec::Row {
		Key: String::from("Row/0"),

		Slots: vec![Slot(
			"Name",
			Codec::Value::Enum::Text(String::from("Zero")),
		)],
	};

	let First =
		Digest::Typed(&[Row.clone(), Other.clone()], |Each| Each.Key.clone())
			.expect("digest first");

	let Second =
		Digest::Typed(&[Other.clone(), Row.clone()], |Each| Each.Key.clone())
			.expect("digest second");

	assert_eq!(First, Second, "typed digest is order independent");

	let mut Changed = Row.clone();

	Changed.Slots[0].Value = Codec::Value::Enum::Text(String::from("changed"));

	let Third = Digest::Typed(&[Changed, Other], |Each| Each.Key.clone())
		.expect("digest changed");

	assert_ne!(First, Third, "typed digest changes with a typed slot value");
}

fn Slot(Name: &str, Value: Codec::Value::Enum) -> Codec::Slot {
	Codec::Slot { Name: Name.to_string(), Value }
}

use Tabular::{Record::Codec, Storage::Row::Digest};
