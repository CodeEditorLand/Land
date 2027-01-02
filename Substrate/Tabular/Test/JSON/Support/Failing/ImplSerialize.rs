//! # Tabular::Test::JSON::Support::Failing::ImplSerialize: serialize always fails with `cannot render`

impl serde::Serialize for super::SupportFailing {
	fn serialize<S: serde::Serializer>(&self, _: S) -> Result<S::Ok, S::Error> {
		Err(serde::ser::Error::custom("cannot render"))
	}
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
