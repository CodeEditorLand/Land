//! # LibraryStore::URIValue_Test::Decode: the decoded path for one JSON value

/// The decoded path for one JSON value.
pub(super) fn Fn(Value: &serde_json::Value) -> String { S!(URI_Value(Value)) }

use super::*;
