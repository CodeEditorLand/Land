//! # Hosted::Boundary::Encode: validate a JSON value and render canonical compact text
//!
//! ## Contract
//!
//! - `Fn(Value, Limit) -> Result<String, BoundaryError>` validates `Value` with
//!   `Check::Fn`, renders compact JSON with `serde_json::to_string`, then
//!   re-checks the rendered text against `MaxBytes`.
//! - Serialization failure returns `ErrorCode::NotSerializable`; limit and key
//!   failures keep the codes from `Check::Fn`.
//!
//! ## Limits
//!
//! - Object key order follows `serde_json::Map` order (the parser preserves
//!   insertion order only when the `preserve_order` feature is enabled).
//! - Numbers render with `serde_json`'s canonical formatting.

/// Validates and renders one JSON value as compact text.
pub fn Fn(
	Value:&serde_json::Value,

	Limit:&super::Limit::BoundaryLimit,
) -> Result<String, super::Error::BoundaryError> {

	super::Check::Fn(Value, Limit)?;

	let Text = serde_json::to_string(Value).map_err(|Error| {
		super::Error::BoundaryError::New(
			super::Error::ErrorCode::NotSerializable,

			"$",

			Error.to_string(),
		)
	})?;

	super::Check::Text(&Text, Limit)?;

	Ok(Text)
}
