//! # Tabular::Record::JSON::Field::Str: Str

/// The string field `Key` of `Value`, if present and a string.
pub fn Fn<'a>(Value: &'a Value, Key: &str) -> Option<&'a str> {
	Hosted::JSON::Field::Str::Fn(Value, Key)
}

use serde_json::Value;
