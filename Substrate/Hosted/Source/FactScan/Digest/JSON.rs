//! # Hosted::FactScan::Digest::JSON: digest of serializable key material
//!
//! ## Contract
//!
//! - `Fn(Value) -> Option<String>`: SHA-256 of the JSON serialization of
//!   `Value`, or `None` when serialization fails.
//!
//! ## Limits
//!
//! - Depends on the order and every field of the serialized value.

/// The digest of the serialized value, or `None` when it cannot be serialized.
pub fn Fn<Value:serde::Serialize + ?Sized>(Value:&Value) -> Option<String> {

	let Bytes = serde_json::to_vec(Value).ok()?;

	Some(crate::Digest::Bytes::Fn(&Bytes))
}
