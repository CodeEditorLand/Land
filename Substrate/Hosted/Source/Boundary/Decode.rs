//! # Hosted::Boundary::Decode: strict decode of JSON text with bounds and prototype-key guard
//!
//! ## Contract
//!
//! - `Fn(Text, Limit) -> Result<serde_json::Value, BoundaryError>` checks the
//!   UTF-8 byte cap, parses JSON text, then runs `Check::Fn`.
//! - Malformed text returns `ErrorCode::MalformedJSON` at path `$`; limit and
//!   key failures keep the codes from `Check::Fn`.
//! - `MUST` never panic on any text.
//!
//! ## Limits
//!
//! - Parsing uses `serde_json::from_str` with its default recursion limit;
//!   `MaxDepth` larger than the parser limit cannot be exercised by text.
//! - Error text for malformed JSON is `serde_json`'s own message.

/// Decodes and validates JSON text.
pub fn Fn(
	Text:&str,

	Limit:&super::Limit::BoundaryLimit,
) -> Result<serde_json::Value, super::Error::BoundaryError> {

	super::Check::Text(Text, Limit)?;

	let Value:serde_json::Value =
		serde_json::from_str(Text).map_err(|Error| {
			super::Error::BoundaryError::New(
				super::Error::ErrorCode::MalformedJSON,

				"$",

				Error.to_string(),
			)
		})?;

	super::Check::Fn(&Value, Limit)?;

	Ok(Value)
}
