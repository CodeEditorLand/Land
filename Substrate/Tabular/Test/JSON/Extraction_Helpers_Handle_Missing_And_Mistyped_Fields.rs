//! # Tabular::Test::JSON::Extraction_Helpers_Handle_Missing_And_Mistyped_Fields: extraction helpers handle missing and mistyped fields

#[test]
fn Fn() {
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

use serde_json::json;
use Tabular::Record::JSON::{
	Decode::{Parse::Fn as Parse, Parse_Optional::Fn as Parse_Optional},
	Encode::{Pretty::Fn as Pretty, Text::Fn as Text},
	Field::{
		Str::Fn as Str,
		String_Map::Fn as String_Map,
		Strings::Fn as Strings,
		Strings_Of::Fn as Strings_Of,
	},
};

use crate::Support::Failing::SupportFailing as Failing;
