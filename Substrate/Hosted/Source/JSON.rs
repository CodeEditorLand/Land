//! # Hosted::JSON: JSON file reads and writes (serde_json)
//!
//! ## Contract
//!
//! - `Parse(<Text>) -> Result<Value, String>`: parses JSON text with
//!   `serde_json`.
//! - `Read(<Path>) -> Result<Value, String>`: reads via `crate::File::Read` and
//!   parses with `Parse`.
//! - `Read_Optional(<Path>) -> Option<Value>`: `None` when unreadable or
//!   malformed (mechanism: `Option`).
//! - `Write(<Path>, <Value>) -> Result<(), String>`: pretty JSON via
//!   `serde_json`, written through `crate::File::Write`.
//! - `Write_Text(<Path>, <Value>) -> Result<(), String>`: compact JSON via
//!   `serde_json`, written through `crate::File::Write`.
//! - Refuses unreadable, unparsable or unwritable JSON as `Err(String)`
//!   (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Writes go through `Hosted::File::Write`, which skips bytes that are
//!   already identical; no schema validation is performed.
//! - Parsing and rendering are direct `serde_json` calls; this module adds only
//!   the file boundary.

use std::path::Path;

use serde::Serialize;

use serde_json::Value;

/// Parses JSON text with `serde_json`.
pub fn Parse(Text:&str) -> Result<Value, String> {

	serde_json::from_str(Text).map_err(|Error| Error.to_string())
}

/// Reads and parses a JSON file.
pub fn Read(Path:&Path) -> Result<Value, String> {

	let Text = crate::File::Read(Path)?;

	Parse(&Text)
}

/// Reads and parses a JSON file, returning `None` when unreadable or malformed.
pub fn Read_Optional(Path:&Path) -> Option<Value> {

	let Text = crate::File::Read_Optional(Path)?;

	serde_json::from_str(&Text).ok()
}

/// Renders `Value` as pretty JSON and writes it to `Path`.
pub fn Write<T:Serialize + ?Sized>(Path:&Path, Value:&T) -> Result<(), String> {

	let Text = serde_json::to_string_pretty(Value)
		.map_err(|Error| Error.to_string())?;

	crate::File::Write(Path, &Text)
}

/// Renders `Value` as compact JSON and writes it to `Path`.
pub fn Write_Text<T:Serialize + ?Sized>(
	Path:&Path,

	Value:&T,
) -> Result<(), String> {

	let Text =
		serde_json::to_string(Value).map_err(|Error| Error.to_string())?;

	crate::File::Write(Path, &Text)
}
