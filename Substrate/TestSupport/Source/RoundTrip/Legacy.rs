//! # TestSupport::RoundTrip::Legacy: legacy-spelling acceptance guard
//!
//! ## Contract
//!
//! - `Fn(<Legacy>, <Expected>) -> serde_json::Value`: deserialize the
//!   legacy-spelled JSON value into `T`, assert its canonical JSON equals the
//!   canonical JSON of `<Expected>` (a `serde(alias = ...)` guard), and return
//!   the canonical JSON.
//!
//! ## Limits
//!
//! - `<Legacy>` must be the full wire object, not only the aliased field.
//! - Panics when the legacy spelling is refused or decodes to another value.

/// Deserialize `Legacy` and assert it decodes to the same value as `Expected`.
pub fn Fn<T>(Legacy: Value, Expected: &T) -> Value
where
	T: Serialize + DeserializeOwned, {
	let Parsed: T =
		serde_json::from_value(Legacy).expect("legacy spelling deserializes");

	let Canonical: Value =
		serde_json::to_value(&Parsed).expect("reserialize legacy value");

	let Expected_JSON: Value =
		serde_json::to_value(Expected).expect("reserialize expected value");

	assert_eq!(
		Canonical, Expected_JSON,
		"legacy spelling decoded to another value"
	);

	Canonical
}

use serde::{Serialize, de::DeserializeOwned};
use serde_json::Value;
