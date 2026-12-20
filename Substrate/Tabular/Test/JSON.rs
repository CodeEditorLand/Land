//! # Tabular::Test::JSON: JSON parse, render and extraction
//!
//! ## Contract
//!
//! - `Parse(<Text>)` MUST return the parsed value and MUST refuse malformed
//!   text (mechanism: `Result`); `Parse_Optional(<Text>)` MUST return `None`
//!   for malformed text.
//! - `Text(<Value>)` MUST render compact JSON and `Pretty(<Value>)` MUST render
//!   indented JSON.
//! - `Str(<Value>, <Key>)` MUST return `Some(<String>)` only for a string
//!   field, `Strings` and `Strings_Of` MUST return the string elements of an
//!   array, and `String_Map` MUST return only string-valued map entries.
//! - Refuses a render failure through `Result` from `Text` and `Pretty`.
//!
//! ## Limits
//!
//! - Only the asserted JSON shapes are covered; numeric map values are
//!   deliberately excluded from `String_Map` and no ordering guarantee is
//!   tested.
//! - `Pretty` is checked only for containing a newline, not for exact
//!   indentation.

#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals)]

use serde_json::json;

use Tabular::JSON::{
	Parse,
	Parse_Optional,
	Pretty,
	Str,
	String_Map,
	Strings,
	Strings_Of,
	Text,
};

#[test]
fn Parse_And_Parse_Optional_Handle_Valid_And_Malformed_Text() {

	let Value = Parse("{\"a\":1}").unwrap();

	assert_eq!(Value.get("a").and_then(|Item| Item.as_u64()), Some(1));

	assert!(Parse("not json").is_err());

	assert_eq!(Parse_Optional("not json"), None);

	assert!(Parse_Optional("{\"a\":1}").is_some());
}

#[test]
fn Pretty_And_Text_Render_JSON() {

	let Value = json!({ "a": 1, "b": ["x"] });

	assert_eq!(Text(&Value).unwrap(), "{\"a\":1,\"b\":[\"x\"]}");

	assert!(Pretty(&Value).unwrap().contains('\n'));
}

#[test]
fn Extraction_Helpers_Read_Strings_Arrays_And_Maps() {

	let Value = json!({
		"dependencies": { "a": "1.0.0", "b": 2 },
		"name": "water",
		"surfaces": ["A/B", 3, "C/D"]
	});

	assert_eq!(Str(&Value, "name"), Some("water"));

	assert_eq!(Str(&Value, "missing"), None);

	assert_eq!(Strings(&Value, "surfaces"), vec!["A/B", "C/D"]);

	assert_eq!(Strings_Of(&Value["surfaces"]), vec!["A/B", "C/D"]);

	assert_eq!(String_Map(&Value, "dependencies").len(), 1);

	assert_eq!(
		String_Map(&Value, "dependencies").get("a").map(String::as_str),

		Some("1.0.0")
	);
}

#[test]
fn Extraction_Helpers_Handle_Missing_And_Mistyped_Fields() {

	let Value = json!({
		"dependencies": ["not", "an", "object"],
		"mixed": { "a": "ok", "b": 2, "c": null },
		"name": 42,
		"surfaces": "not an array"
	});

	assert_eq!(Str(&Value, "name"), None);

	assert_eq!(Str(&Value, "missing"), None);

	assert_eq!(Str(&json!("scalar"), "name"), None);

	assert!(Strings(&Value, "surfaces").is_empty());

	assert!(Strings(&Value, "missing").is_empty());

	assert!(Strings_Of(&json!("scalar")).is_empty());

	assert_eq!(Strings_Of(&json!([1, "x", null, "y"])), vec!["x", "y"]);

	assert!(String_Map(&Value, "dependencies").is_empty());

	assert!(String_Map(&Value, "missing").is_empty());

	assert_eq!(String_Map(&Value, "mixed").len(), 1);

	assert_eq!(
		String_Map(&Value, "mixed").get("a").map(String::as_str),

		Some("ok")
	);
}

struct Failing;

impl serde::Serialize for Failing {

	fn serialize<S:serde::Serializer>(&self, _:S) -> Result<S::Ok, S::Error> {
		Err(serde::ser::Error::custom("cannot render"))
	}
}

#[test]
fn Render_Failures_Surface_As_Errors() {

	assert!(Text(&Failing).is_err());

	assert!(Pretty(&Failing).is_err());
}
