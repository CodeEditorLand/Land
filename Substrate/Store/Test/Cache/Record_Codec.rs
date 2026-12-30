//! # LibraryStore::Test::Cache::Record_Codec: typed binary envelope round-trip

use LibraryStore::Cache::FactScan::Record;

#[test]
fn Fn() {

	let Value = crate::Build_Envelope("key-1");

	let Bytes = Record::Encode(&Value).expect("encodes");

	assert!(Bytes.starts_with(b"LFC1"));

	let Decoded = Record::Decode(&Bytes, "key-1").expect("decodes");

	assert_eq!(Decoded.Schema, Value.Schema);

	assert_eq!(Decoded.Key, "key-1");

	assert_eq!(Decoded.Version, "store-factscan-test/1");

	assert_eq!(Decoded.Relative, "vs/a.ts");

	assert_eq!(Decoded.Content_SHA256, "content-sha");

	assert_eq!(Decoded.Kinds_SHA256, "kinds-sha");

	assert_eq!(Decoded.Enums_SHA256, "enums-sha");

	assert_eq!(Decoded.Payload, b"payload");

	// A lookup under another key rejects the stored record.
	assert!(Record::Decode(&Bytes, "key-2").is_none());

	// Trailing bytes are refused.
	let mut Trailing = Bytes.clone();

	Trailing.push(0);

	assert!(Record::Decode(&Trailing, "key-1").is_none());

	// Truncated and corrupt bytes are refused.
	assert!(Record::Decode(&Bytes[..Bytes.len() - 1], "key-1").is_none());

	assert!(Record::Decode(b"garbage", "key-1").is_none());

	// A foreign schema tag is refused by encode and by decode.
	let mut Foreign = crate::Build_Envelope("key-1");

	Foreign.Schema = String::from("land.fact-cache/other");

	assert!(Record::Encode(&Foreign).is_err());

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

	assert!(Record::Decode(&Foreign_Bytes, "key-1").is_none());

	// An empty key is refused.
	let mut Empty = crate::Build_Envelope("key-1");

	Empty.Key = String::new();

	assert!(Record::Encode(&Empty).is_err());
}
