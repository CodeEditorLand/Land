//! # Tabular::Record::JSON::Field::Strings: Strings

/// The array of strings under `Key`, empty when missing or mistyped.
pub fn Fn(Value: &Value, Key: &str) -> Vec<String> {
	Hosted::JSON::Field::Strings::Fn(Value, Key)
}

use serde_json::Value;
