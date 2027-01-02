//! # Tabular::Test::JSON::Parse_And_Parse_Optional_Handle_Valid_And_Malformed_Text: parse and parse optional handle valid and malformed text

#[test]
fn Fn() {
	assert_eq!(
		Parse("{\"a\":1}").unwrap().get("a").and_then(|Item| Item.as_u64()),
		Some(1)
	);

	assert!(Parse("not json").is_err());

	assert_eq!(Parse_Optional("not json"), None);

	assert!(Parse_Optional("{\"a\":1}").is_some());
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
