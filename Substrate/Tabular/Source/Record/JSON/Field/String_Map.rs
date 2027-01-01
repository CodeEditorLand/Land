//! # Tabular::Record::JSON::Field::String_Map: String_Map

/// The object of string fields under `Key`, empty when missing or mistyped.
pub fn Fn(Value: &Value, Key: &str) -> BBTreeMap<String, String> {
	Hosted::JSON::Field::String_Map::Fn(Value, Key)
}

use bbtree::unsync::BBTreeMap;
use serde_json::Value;
