//! # TestSupport::Wire::Absent: legacy wire key must not be emitted
//!
//! ## Contract
//!
//! - `Fn(<JSON>, <Key>)`: assert `<Key>` is absent from the serialized JSON
//!   object (a legacy acronym spelling that `serde(rename)` replaced).
//!
//! ## Limits
//!
//! - Panics with the offending JSON when the legacy key is present.

/// Assert the legacy wire key is not emitted.
pub fn Fn(JSON: &Value, Key: &str) {
	assert!(
		JSON.get(Key).is_none(),
		"legacy wire key `{Key}` was emitted in {JSON}"
	);
}

use serde_json::Value;
