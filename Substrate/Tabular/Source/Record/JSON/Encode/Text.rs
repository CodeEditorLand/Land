//! # Tabular::Record::JSON::Encode::Text: Text

/// Renders a value as compact JSON.
pub fn Fn<T:Serialize + ?Sized>(Value:&T) -> Result<String, String> {

	serde_json::to_string(Value).map_err(|Error| Error.to_string())
}

use bbtree::unsync::BBTreeMap;

use serde::Serialize;

use serde_json::Value;
