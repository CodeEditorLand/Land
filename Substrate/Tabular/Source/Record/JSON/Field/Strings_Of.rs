//! # Tabular::Record::JSON::Field::Strings_Of: Strings_Of

/// The strings of an array value, empty when not an array.
pub fn Fn(Value: &Value) -> Vec<String> {
	Hosted::JSON::Field::Strings_Of::Fn(Value)
}

use serde_json::Value;
