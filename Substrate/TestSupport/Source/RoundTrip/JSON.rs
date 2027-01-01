//! # TestSupport::RoundTrip::JSON: serialize, deserialize and compare
//!
//! ## Contract
//!
//! - `Fn(<Value>) -> serde_json::Value`: serialize `<Value>` to JSON text,
//!   deserialize it back into the same type, re-serialize and assert both JSON
//!   values are equal; return the canonical JSON value so callers can assert
//!   wire keys with `Wire::Key`/`Wire::Absent`.
//!
//! ## Limits
//!
//! - Equality is canonical JSON equality; a DTO need not derive `PartialEq`.
//! - Panics on a serialization or deserialization failure.

/// Serialize `Value`, deserialize it back and assert the canonical JSON is
/// unchanged.
pub fn Fn<T>(Value: &T) -> Value
where
	T: Serialize + DeserializeOwned, {
	let Text = serde_json::to_string(Value).expect("serialize");

	let Parsed: T = serde_json::from_str(&Text).expect("deserialize");

	let First: Value = serde_json::from_str(&Text).expect("json value");

	let Second: Value =
		serde_json::to_value(&Parsed).expect("reserialize parsed value");

	assert_eq!(First, Second, "round trip changed the canonical wire value");

	First
}

use serde::{Serialize, de::DeserializeOwned};
use serde_json::Value;
