//! # Tabular::Test::JSON::Pretty_And_Text_Render_JSON: pretty and text render json

#[test]
fn Fn() {
	let Value = json!({ "a": 1, "b": ["x"] });

	assert_eq!(Text(&Value).unwrap(), "{\"a\":1,\"b\":[\"x\"]}");

	assert!(Pretty(&Value).unwrap().contains('\n'));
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
