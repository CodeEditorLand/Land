//! # Tabular::Record::JSON::Decode::Parse: Parse

/// Parses JSON text into a value.
pub fn Fn(Text:&str) -> Result<Value, String> {

	serde_json::from_str(Text).map_err(|Error| Error.to_string())
}

use bbtree::unsync::BBTreeMap;

use serde::Serialize;

use serde_json::Value;

use crate::Record::JSON::Encode::Text::Fn as Text;
