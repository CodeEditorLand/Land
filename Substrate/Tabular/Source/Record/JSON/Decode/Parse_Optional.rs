//! # Tabular::Record::JSON::Decode::Parse_Optional: Parse_Optional

/// Parses JSON text, returning `None` when it does not parse.
pub fn Fn(Text:&str) -> Option<Value> { serde_json::from_str(Text).ok() }

use bbtree::unsync::BBTreeMap;

use serde::Serialize;

use serde_json::Value;

use crate::Record::JSON::Encode::Text::Fn as Text;
