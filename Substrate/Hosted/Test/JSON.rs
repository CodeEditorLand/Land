//! # Hosted::Test::JSON: JSON file reads, writes and parsing
//!
//! ## Contract
//!
//! - `JSON::Write::Fn(<Path>, <Value>)` MUST create missing parent directories
//!   and write pretty JSON that `JSON::Read` parses back with the same value.
//! - `JSON::ReadOptional::Fn(<Path>)` MUST return `None` for a missing file
//!   (mechanism: `Option`).
//! - `JSON::Parse::Fn(<Text>)` MUST parse valid JSON and MUST return `Err` for
//!   invalid text (mechanism: `Result`).
//! - `JSON::WriteText::Fn(<Path>, <Value>)` MUST write compact JSON with no
//!   newline.
//! - `JSON::Field::{Str, Strings, Strings_Of, String_Map}` MUST extract string
//!   fields without panicking on a missing or mistyped field.
//! - `JSON::Read::Fn` and `File::Reads::Read::Fn` MUST name the failing path in their
//!   error text so a bad file is identifiable from the message alone.
//!
//! ## Limits
//!
//! - Uses a temporary directory keyed by process id and removes it at the end;
//!   a panic leaves it behind.
//! - Does not cover schema validation, concurrent writers or permission
//!   failures.
//!
//! Because: file I/O is the only thing `Hosted::JSON` adds over
//! `Tabular::JSON`, so the test pins that boundary.

#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals)]

mod Support;

#[test]
fn Fn() {
	let Root = crate::Support::Root::Fn("HostedJSON");

	let File = Root.join("nested").join("value.json");

	JSON::Write::Fn(
		&File,
		&serde_json::json!({ "a": [1, 2], "name": "hosted" }),
	)
	.unwrap();

	assert_eq!(
		JSON::Read::Fn(&File)
			.unwrap()
			.get("name")
			.and_then(|Item| Item.as_str()),
		Some("hosted")
	);

	assert!(File::Reads::Read::Fn(&File).unwrap().contains('\n'));

	assert!(JSON::ReadOptional::Fn(&Root.join("missing.json")).is_none());

	assert_eq!(
		JSON::Parse::Fn("{\"a\":1}")
			.unwrap()
			.get("a")
			.and_then(|Item| Item.as_u64()),
		Some(1)
	);

	assert!(JSON::Parse::Fn("not json").is_err());

	let Malformed = Root.join("malformed.json");

	std::fs::write(&Malformed, "not json").unwrap();

	let Parse_Error = JSON::Read::Fn(&Malformed).unwrap_err();

	assert!(
		Parse_Error.contains("malformed.json") && Parse_Error.contains("parse"),
		"JSON read error must name the path and operation: {Parse_Error}"
	);

	let Read_Error = File::Reads::Read::Fn(&Root.join("missing.json")).unwrap_err();

	assert!(
		Read_Error.contains("missing.json"),
		"file read error must name the path: {Read_Error}"
	);

	let Field_Value = serde_json::json!({
		"name": "hosted",
		"nested": { "a": "x", "b": 1 },
		"tags": ["a", 2, "b"]
	});

	assert_eq!(JSON::Field::Str::Fn(&Field_Value, "name"), Some("hosted"));

	assert_eq!(JSON::Field::Str::Fn(&Field_Value, "missing"), None);

	assert_eq!(
		JSON::Field::Strings::Fn(&Field_Value, "tags"),
		vec!["a".to_string(), "b".to_string()]
	);

	assert_eq!(
		JSON::Field::Strings_Of::Fn(&Field_Value["tags"]),
		vec!["a".to_string(), "b".to_string()]
	);

	let Nested = JSON::Field::String_Map::Fn(&Field_Value, "nested");

	assert_eq!(Nested.get("a").map(String::as_str), Some("x"));

	assert_eq!(Nested.len(), 1);

	let TextFile = Root.join("compact.json");

	JSON::WriteText::Fn(&TextFile, &serde_json::json!({ "a": 1 })).unwrap();

	assert_eq!(File::Reads::Read::Fn(&TextFile).unwrap(), "{\"a\":1}");

	let _ = std::fs::remove_dir_all(&Root);
}

use Hosted::{File, JSON};
