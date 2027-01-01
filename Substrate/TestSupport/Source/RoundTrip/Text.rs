//! # TestSupport::RoundTrip::Text: serialize, deserialize and compare text
//!
//! ## Contract
//!
//! - `Fn(<Value>) -> String`: serialize `<Value>` to JSON text, deserialize it
//!   back and re-serialize, asserting both texts are identical; return the
//!   canonical text.
//!
//! ## Limits
//!
//! - Pins deterministic field order and spelling of the serializer; a DTO need
//!   not derive `PartialEq`.

/// Serialize `Value`, deserialize it back and assert the canonical text is
/// unchanged.
pub fn Fn<T>(Value: &T) -> String
where
	T: Serialize + DeserializeOwned, {
	let First = serde_json::to_string(Value).expect("serialize");

	let Parsed: T = serde_json::from_str(&First).expect("deserialize");

	let Second =
		serde_json::to_string(&Parsed).expect("reserialize parsed value");

	assert_eq!(First, Second, "round trip changed the canonical wire text");

	First
}

use serde::{Serialize, de::DeserializeOwned};
