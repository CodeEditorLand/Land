//! # Hosted::JSON::Parse: parse JSON text
//!
//! ## Contract
//!
//! - `Fn(<Text>) -> Result<Value, String>`: parses JSON text with
//!   `serde_json`.
//! - Refuses malformed JSON as `Err` with the `serde_json` message (mechanism:
//!   `Result`/`map_err`).
//!
//! ## Limits
//!
//! - No schema validation; any JSON value is accepted.
//! - Error text is `serde_json`'s own.

/// Parses JSON text with `serde_json`.
pub fn Fn(Text:&str) -> Result<serde_json::Value, String> {
	serde_json::from_str(Text).map_err(|Error| Error.to_string())
}
