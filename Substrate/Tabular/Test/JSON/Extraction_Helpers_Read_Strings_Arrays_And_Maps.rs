//! # Tabular::Test::JSON::Extraction_Helpers_Read_Strings_Arrays_And_Maps: extraction helpers read strings arrays and maps

#[test]
fn Fn() {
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
