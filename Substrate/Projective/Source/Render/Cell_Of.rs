//! # Projective::Render::Cell_Of: one field of a record as a typed cell row
//!
//! ## Contract
//!
//! - `Fn(Row, Field) -> Cell::Struct` MUST classify JSON arrays/objects as
//!   `Cell::Code` and all other values as `Cell::Auto`.
//!
//! ## Limits
//!
//! - Reads the record value only; no rendering.

/// One field of a record value as a typed cell row: a JSON array or object is
/// code by its type (its strings may carry spaces); every other value is
/// decided from its text.
pub fn Fn(Row:&serde_json::Value, Field:&str) -> super::Cell::Struct {

	match Row.get(Field) {
		Some(serde_json::Value::Array(_))

		| Some(serde_json::Value::Object(_)) => {
			super::Cell::Code(super::Text::Value_Of::Fn(Row, Field))
		},

		_ => super::Cell::Auto(super::Text::Value_Of::Fn(Row, Field)),
	}
}
