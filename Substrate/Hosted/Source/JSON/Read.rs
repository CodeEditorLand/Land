//! # Hosted::JSON::Read: read and parse a JSON file
//!
//! ## Contract
//!
//! - `Fn(<Path>) -> Result<Value, String>`: reads via `File::Reads::Read` and parses
//!   with `Parse::Fn`.
//! - Refuses an unreadable file or malformed JSON as `Err` naming the path
//!   (mechanism: `Result`/`map_err`).
//!
//! ## Limits
//!
//! - Reads the whole file into memory.
//! - No schema validation.

/// Reads and parses a JSON file.
pub fn Fn(Path: &Path) -> Result<Value, String> {
	let Text = crate::File::Reads::Read::Fn(Path)?;

	super::Parse::Fn(&Text)
		.map_err(|Error| format!("parse {}: {Error}", Path.display()))
}

use std::path::Path;

use serde_json::Value;
