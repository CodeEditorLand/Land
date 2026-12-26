//! # Tabular::Record::JSON::Field::Strings: Strings

/// The array of strings under `Key`, empty when missing or mistyped.
pub fn Fn(Value:&Value, Key:&str) -> Vec<String> {

	Value.get(Key).map(Strings_Of).unwrap_or_default()
}

use bbtree::unsync::BBTreeMap;

use serde::Serialize;

use serde_json::Value;

use crate::Record::JSON::Field::Strings_Of::Fn as Strings_Of;
