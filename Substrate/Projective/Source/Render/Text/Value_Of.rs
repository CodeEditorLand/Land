//! # Projective::Render::Text::Value_Of: one field of a record as text
//!
//! ## Contract
//!
//! - `Fn(Row, Field) -> String` MUST return one field of a record value as
//!   text; a missing or null field is `-`.
//!
//! ## Limits
//!
//! - Reads the record value only.

/// One field of a record value as text.
pub(in crate::Render) fn Fn(Row: &serde_json::Value, Field: &str) -> String {
	match Row.get(Field) {
		Some(serde_json::Value::String(Each)) => Each.clone(),

		Some(serde_json::Value::Number(Each)) => Each.to_string(),

		Some(serde_json::Value::Bool(Each)) => Each.to_string(),

		Some(serde_json::Value::Null) | None => String::from("-"),

		Some(Other) => Other.to_string(),
	}
}
