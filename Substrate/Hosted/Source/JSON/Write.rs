//! # Hosted::JSON::Write: write pretty JSON to a file
//!
//! ## Contract
//!
//! - `Fn(<Path>, <Value>) -> Result<(), String>`: pretty JSON via `serde_json`,
//!   written through `File::Writes::Write`.
//! - Refuses a serialisation or write failure as `Err` naming the path
//!   (mechanism: `Result`/`map_err`).
//!
//! ## Limits
//!
//! - Writes go through `File::Writes::Write`, which skips bytes that are already
//!   identical; no schema validation is performed.

/// Renders `Value` as pretty JSON and writes it to `Path`.
pub fn Fn<T: Serialize + ?Sized>(Path: &Path, Value: &T) -> Result<(), String> {
	let Text = serde_json::to_string_pretty(Value)
		.map_err(|Error| format!("serialize {}: {Error}", Path.display()))?;

	crate::File::Writes::Write::Fn(Path, &Text)
}

use std::path::Path;

use serde::Serialize;
