//! # Hosted::FactScan::Digest::JSON: digest of serializable key material
//!
//! ## Contract
//!
//! - `Fn(Value) -> Option<String>`: SHA-256 of the JSON serialization of
//!   `Value`, or `None` when serialization fails; the serializer writes
//!   straight into the SHA-256 stream through `Hosted::Digest::Stream::Writer`
//!   without an intermediate JSON buffer, and the bytes hashed are exactly
//!   `serde_json::to_vec(Value)`.
//!
//! ## Limits
//!
//! - Depends on the order and every field of the serialized value.

/// The digest of the serialized value, or `None` when it cannot be serialized.
pub fn Fn<Value: serde::Serialize + ?Sized>(Value: &Value) -> Option<String> {
	let mut Writer = crate::Digest::Stream::Writer::New();

	serde_json::to_writer(&mut Writer, Value).ok()?;

	Some(Writer.Finish())
}
