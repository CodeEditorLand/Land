//! # LibraryStore::Test::Cache::Record_Codec: typed binary envelope round-trip

use Hosted::FactScan::Record;

use crate::Payload;

#[test]
fn Fn() {
	let Value = Record::Struct::New(
		"key-1",
		"v1",
		"vs/a.ts",
		"content-sha",
		"kinds-sha",
		"enums-sha",
		Payload::Symbols {
			Enums:vec![(String::from("A"), String::from("a"))],

			Consts:vec![(String::from("B"), String::from("b"))],
		},
	);

	let Bytes =
		LibraryStore::Cache::FactScan::Record::Encode(&Value).expect("encodes");

	assert!(Bytes.starts_with(b"LFC1"));

	let Decoded =
		LibraryStore::Cache::FactScan::Record::Decode::<Payload>(&Bytes, "key-1")
			.expect("decodes");

	assert_eq!(Decoded.Data, Value.Data);

	assert_eq!(Decoded.Schema, Value.Schema);

	assert_eq!(Decoded.Key, "key-1");

	assert_eq!(Decoded.Version, "v1");

	assert_eq!(Decoded.Relative, "vs/a.ts");

	assert_eq!(Decoded.Content_SHA256, "content-sha");

	assert_eq!(Decoded.Kinds_SHA256, "kinds-sha");

	assert_eq!(Decoded.Enums_SHA256, "enums-sha");

	// A lookup under another key rejects the stored record.
	assert!(
		LibraryStore::Cache::FactScan::Record::Decode::<Payload>(
			&Bytes, "key-2"
		)
		.is_none()
	);

	// Trailing bytes are refused.
	let mut Trailing = Bytes.clone();

	Trailing.push(0);

	assert!(
		LibraryStore::Cache::FactScan::Record::Decode::<Payload>(
			&Trailing, "key-1"
		)
		.is_none()
	);

	// Truncated and corrupt bytes are refused.
	assert!(
		LibraryStore::Cache::FactScan::Record::Decode::<Payload>(
			&Bytes[..Bytes.len() - 1],
			"key-1"
		)
		.is_none()
	);

	assert!(
		LibraryStore::Cache::FactScan::Record::Decode::<Payload>(
			b"garbage", "key-1"
		)
		.is_none()
	);

	// A foreign schema tag is refused by encode and by decode.
	let mut Foreign = Value.clone();

	Foreign.Schema = String::from("land.fact-cache/other");

	assert!(
		LibraryStore::Cache::FactScan::Record::Encode(&Foreign).is_err()
	);

	let mut Foreign_Bytes = Bytes.clone();

	let Schema_At = 4 + 4;

	let Schema_Len = u32::from_le_bytes([
		Foreign_Bytes[4],
		Foreign_Bytes[5],
		Foreign_Bytes[6],
		Foreign_Bytes[7],
	]) as usize;

	assert_eq!(
		&Foreign_Bytes[Schema_At..Schema_At + Schema_Len],
		Hosted::FactScan::Schema.as_bytes()
	);

	Foreign_Bytes[Schema_At + Schema_Len - 1] = b'2';

	assert!(
		LibraryStore::Cache::FactScan::Record::Decode::<Payload>(
			&Foreign_Bytes,
			"key-1"
		)
		.is_none()
	);

	// An empty key is refused.
	let mut Empty = Value.clone();

	Empty.Key = String::new();

	assert!(LibraryStore::Cache::FactScan::Record::Encode(&Empty).is_err());
}
