//! # Hosted::Test::JSON: JSON file reads, writes and parsing
//!
//! ## Contract
//!
//! - `JSON::Write(<Path>, <Value>)` MUST create missing parent directories and
//!   write pretty JSON that `JSON::Read` parses back with the same value.
//! - `JSON::Read_Optional(<Path>)` MUST return `None` for a missing file
//!   (mechanism: `Option`).
//! - `JSON::Parse(<Text>)` MUST parse valid JSON and MUST return `Err` for
//!   invalid text (mechanism: `Result`).
//! - `JSON::Write_Text(<Path>, <Value>)` MUST write compact JSON with no
//!   newline.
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

use Hosted::{File, JSON};

#[test]
fn JSON_Reads_Writes_And_Parses() {

	let Root =
		std::env::temp_dir().join(format!("HostedJSON-{}", std::process::id()));

	let _ = std::fs::remove_dir_all(&Root);

	let File = Root.join("nested").join("value.json");

	JSON::Write(&File, &serde_json::json!({ "a": [1, 2], "name": "hosted" }))
		.unwrap();

	let Value = JSON::Read(&File).unwrap();

	assert_eq!(
		Value.get("name").and_then(|Item| Item.as_str()),

		Some("hosted")
	);

	assert!(File::Read(&File).unwrap().contains('\n'));

	assert!(JSON::Read_Optional(&Root.join("missing.json")).is_none());

	assert_eq!(
		JSON::Parse("{\"a\":1}")
			.unwrap()
			.get("a")
			.and_then(|Item| Item.as_u64()),

		Some(1)
	);

	assert!(JSON::Parse("not json").is_err());

	let TextFile = Root.join("compact.json");

	JSON::Write_Text(&TextFile, &serde_json::json!({ "a": 1 })).unwrap();

	assert_eq!(File::Read(&TextFile).unwrap(), "{\"a\":1}");

	let _ = std::fs::remove_dir_all(&Root);
}
