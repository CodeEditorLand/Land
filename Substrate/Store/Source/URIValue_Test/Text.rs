//! # LibraryStore::URIValue_Test::Text: the decoded path for one URL or path string

/// The decoded path for one URL or path string.
pub(super) fn Fn(Value:&str) -> String {

	Decode::Fn(&serde_json::Value::String(Value.to_string()))
}

use super::*;
