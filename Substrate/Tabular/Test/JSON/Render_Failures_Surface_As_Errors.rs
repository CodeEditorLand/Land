//! # Tabular::Test::JSON::Render_Failures_Surface_As_Errors: render failures surface as errors

#[test]
fn Fn() {
	assert!(Text(&Failing).is_err());

	assert!(Pretty(&Failing).is_err());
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
