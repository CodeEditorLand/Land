//! # LibraryStore::UriValue_Test::Decode: the decoded path for one JSON value

use super::*;

/// The decoded path for one JSON value.
pub(super) fn Fn(Value:&serde_json::Value) -> String { S!(Uri_Value(Value)) }
