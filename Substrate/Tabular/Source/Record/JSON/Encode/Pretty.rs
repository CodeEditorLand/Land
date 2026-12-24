//! # Tabular::Record::JSON::Encode::Pretty: Pretty

use bbtree::unsync::BBTreeMap;
use serde::Serialize;
use serde_json::Value;

/// Renders a value as pretty JSON.
pub fn Fn<T:Serialize + ?Sized>(Value:&T) -> Result<String, String> {
	serde_json::to_string_pretty(Value).map_err(|Error| Error.to_string())
}
