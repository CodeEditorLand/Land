//! # TestSupport::Wire::Key: required canonical wire key
//!
//! ## Contract
//!
//! - `Fn(<JSON>, <Key>) -> serde_json::Value`: assert `<Key>` exists on the
//!   serialized JSON object and return its value.
//!
//! ## Limits
//!
//! - Panics with the offending JSON when the key is absent.

/// Assert the canonical wire key exists and return its value.
pub fn Fn(JSON: &Value, Key: &str) -> Value {
	JSON.get(Key)
		.unwrap_or_else(|| panic!("missing wire key `{Key}` in {JSON}"))
		.clone()
}

use serde_json::Value;
