//! # Tabular::Test::JSON::Support::Failing: a type whose serializer always fails, for render-failure tests

pub struct SupportFailing;

#[path = "Failing/ImplSerialize.rs"]
pub mod ImplSerialize;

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
