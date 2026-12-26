//! # Tabular::Record::JSON::Field::Strings_Of: Strings_Of

/// The strings of an array value, empty when not an array.
pub fn Fn(Value:&Value) -> Vec<String> {

	Value
		.as_array()
		.map(|Items| {
			Items
				.iter()
				.filter_map(|Item| Item.as_str().map(|Text| Text.to_string()))
				.collect()
		})
		.unwrap_or_default()
}

use bbtree::unsync::BBTreeMap;

use serde::Serialize;

use serde_json::Value;

use crate::Record::JSON::Encode::Text::Fn as Text;
