//! # Hosted::JSON::WriteText: write compact JSON to a file
//!
//! ## Contract
//!
//! - `Fn(<Path>, <Value>) -> Result<(), String>`: compact JSON via
//!   `serde_json`, written through `File::Write`.
//! - Refuses a serialisation or write failure as `Err` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Writes go through `File::Write`, which skips bytes that are already
//!   identical; no schema validation is performed.

/// Renders `Value` as compact JSON and writes it to `Path`.
pub fn Fn<T: Serialize + ?Sized>(Path: &Path, Value: &T) -> Result<(), String> {
	let Text =
		serde_json::to_string(Value).map_err(|Error| Error.to_string())?;

	crate::File::Write::Fn(Path, &Text)
}

use std::path::Path;

use serde::Serialize;
