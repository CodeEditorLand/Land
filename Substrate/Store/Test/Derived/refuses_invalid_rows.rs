//! # LibraryStore::Test::Derived::refuses_invalid_rows: codec and metadata refusals

#[test]
fn Fn() {
	let Valid = Row::DerivedRowType {
		Kind: Kind::DerivedKindEnum::MainThreadProtocol,

		Key: String::from("protocol.request"),

		Values: vec![
			Column::DerivedColumn {
				Name: String::from("Direction"),

				Value: Value::DerivedValueEnum::Text(String::from(
					"CocoonToMain",
				)),
			},
			Column::DerivedColumn {
				Name: String::from("ParameterShape"),

				Value: Value::DerivedValueEnum::TextList(vec![
					String::from("id"),
					String::from("payload"),
				]),
			},
			Column::DerivedColumn {
				Name: String::from("Event"),

				Value: Value::DerivedValueEnum::Flag(true),
			},
		],

		Provenance: String::from("Test.Derived"),

		Source_Digest: "0123456789abcdef".repeat(4),
	};

	let Encoded = Codec::Encode(&Valid).expect("encodes");

	assert_eq!(&Encoded[..4], b"LDK1");

	assert_eq!(Codec::Decode(&Encoded).expect("decodes"), Valid);

	let View = Codec::Decode_View(&Encoded).expect("decodes borrowed view");

	assert_eq!(View.Kind, Valid.Kind);

	assert_eq!(View.Key, Valid.Key.as_str());

	assert_eq!(View.Values.len(), Valid.Values.len());

	assert_eq!(View.Provenance, Valid.Provenance.as_str());

	assert_eq!(View.Source_Digest, Valid.Source_Digest.as_str());

	// Bad magic.
	let mut Wrong_Magic = Encoded.clone();

	Wrong_Magic[3] = b'X';

	assert!(Codec::Decode(&Wrong_Magic).is_err());

	assert!(Codec::Decode_View(&Wrong_Magic).is_err());

	// Truncation.
	assert!(Codec::Decode(&Encoded[..Encoded.len() - 1]).is_err());

	// Trailing bytes.
	let mut Trailing = Encoded.clone();

	Trailing.push(0);

	assert!(Codec::Decode(&Trailing).is_err());

	// Unknown kind tag (byte 4).
	let mut Wrong_Kind = Encoded.clone();

	Wrong_Kind[4] = 99;

	assert!(Codec::Decode(&Wrong_Kind).is_err());

	// Unknown value tag in a hand-built row.
	let mut Unknown_Value = b"LDK1".to_vec();

	Unknown_Value.push(1);

	Unknown_Value.extend_from_slice(&1u32.to_le_bytes());

	Unknown_Value.extend_from_slice(b"k");

	Unknown_Value.extend_from_slice(&1u32.to_le_bytes());

	Unknown_Value.extend_from_slice(b"c");

	Unknown_Value.push(9);

	assert!(Codec::Decode(&Unknown_Value).is_err());

	// Invalid UTF-8 in the key.
	let mut Invalid_UTF8 = b"LDK1".to_vec();

	Invalid_UTF8.push(1);

	Invalid_UTF8.extend_from_slice(&1u32.to_le_bytes());

	Invalid_UTF8.push(0xFF);

	assert!(Codec::Decode(&Invalid_UTF8).is_err());

	// Row validation refusals.
	let mut Empty_Key = Valid.clone();

	Empty_Key.Key = String::new();

	assert!(Empty_Key.Validate().is_err());

	let mut Empty_Provenance = Valid.clone();

	Empty_Provenance.Provenance = String::new();

	assert!(Empty_Provenance.Validate().is_err());

	let mut Bad_Digest = Valid.clone();

	Bad_Digest.Source_Digest = String::from("not-hex");

	assert!(Bad_Digest.Validate().is_err());

	let mut Duplicate_Column = Valid.clone();

	Duplicate_Column.Values.push(Column::DerivedColumn {
		Name: String::from("Arity"),

		Value: Value::DerivedValueEnum::Unsigned(3),
	});

	assert!(Duplicate_Column.Validate().is_err());

	assert!(Codec::Encode(&Empty_Key).is_err());

	// Rows without metadata are refused.
	let Raw = crate::Support::Shared::Scratch::Fn("derived-no-metadata");

	{
		let DB = redb::Database::create(&Raw).expect("creates");

		let Write = DB.begin_write().expect("begins");

		{
			let mut Table = Write
				.open_table(
					Tabular::Storage::Table::Derived::MainThreadProtocol::Const,
				)
				.expect("opens");

			Table
				.insert(Valid.Key.as_str(), Encoded.as_slice())
				.expect("inserts");
		}

		Write.commit().expect("commits");
	}

	assert!(
		LibraryStore::Derived::Read::Fn(
			&Raw,
			Kind::DerivedKindEnum::MainThreadProtocol
		)
		.is_err()
	);

	let _ = std::fs::remove_file(&Raw);

	// A metadata schema mismatch is refused.
	let Store = crate::Support::Shared::Scratch::Fn("derived-schema");

	LibraryStore::Derived::Publish::Fn(&Store, &[Valid.clone()])
		.expect("publishes");

	{
		let DB = redb::Database::create(&Store).expect("reopens");

		let Write = DB.begin_write().expect("begins");

		{
			let Metadata: redb::TableDefinition<
				'static,
				&'static str,
				&'static [u8],
			> = redb::TableDefinition::new("Metadata");

			let mut Table = Write.open_table(Metadata).expect("opens");

			Table
				.insert(
					"Metadata/derived/MainThreadProtocol",

					b"{\"Schema\":\"Land.Derived.MainThreadProtocol/0\",\"Scope\":\"global\"}"
						.as_slice(),
				)
				.expect("tampers");
		}

		Write.commit().expect("commits");
	}

	let Problem = LibraryStore::Derived::Read::Fn(
		&Store,
		Kind::DerivedKindEnum::MainThreadProtocol,
	)
	.expect_err("schema mismatch is refused");

	assert!(Problem.contains("schema"), "problem was: {Problem}");

	let _ = std::fs::remove_file(&Store);
}

use LibraryStore::Derived::{Codec, Column, Kind, Row, Value};
