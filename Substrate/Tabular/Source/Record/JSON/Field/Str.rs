//! # Tabular::Record::JSON::Field::Str: Str

/// The string field `Key` of `Value`, if present and a string.
pub fn Fn<'a>(Value:&'a Value, Key:&str) -> Option<&'a str> {

	Value.get(Key).and_then(|Item| Item.as_str())
}

use bbtree::unsync::BBTreeMap;

use serde::Serialize;

use serde_json::Value;
