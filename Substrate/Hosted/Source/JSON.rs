//! # Hosted::JSON: JSON file reads and writes (serde_json over Tabular::JSON)
//!
//! ## Contract
//!
//! - `Parse(<Text>) -> Result<Value, String>`: delegates to
//!   `Tabular::JSON::Parse`.
//! - `Read(<Path>) -> Result<Value, String>`: reads via `crate::File::Read` and
//!   parses with `Tabular::JSON::Parse`.
//! - `Read_Optional(<Path>) -> Option<Value>`: `None` when unreadable or
//!   malformed (mechanism: `Option`).
//! - `Write(<Path>, <Value>) -> Result<(), String>`: pretty JSON via
//!   `Tabular::JSON::Pretty`, written through `crate::File::Write`.
//! - `Write_Text(<Path>, <Value>) -> Result<(), String>`: compact JSON via
//!   `Tabular::JSON::Text`, written through `crate::File::Write`.
//! - Refuses unreadable, unparsable or unwritable JSON as `Err(String)`
//!   (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Writes go through `Hosted::File::Write`, which skips bytes that are
//!   already identical; no schema validation is performed.
//! - Parsing is delegated to `Tabular::JSON`; this module adds only the file
//!   boundary.

use std::path::Path;

use serde::Serialize;
use serde_json::Value;

/// Parses JSON text (shared `Tabular::JSON` owner).
pub fn Parse(Text:&str) -> Result<Value, String> { Tabular::JSON::Parse(Text) }

/// Reads and parses a JSON file.
pub fn Read(Path:&Path) -> Result<Value, String> {
	let Text = crate::File::Read(Path)?;

	Tabular::JSON::Parse(&Text)
}

/// Reads and parses a JSON file, returning `None` when unreadable or malformed.
pub fn Read_Optional(Path:&Path) -> Option<Value> {
	let Text = crate::File::Read_Optional(Path)?;

	Tabular::JSON::Parse_Optional(&Text)
}

/// Renders `Value` as pretty JSON and writes it to `Path`.
pub fn Write<T:Serialize + ?Sized>(Path:&Path, Value:&T) -> Result<(), String> {
	let Text = Tabular::JSON::Pretty(Value)?;

	crate::File::Write(Path, &Text)
}

/// Renders `Value` as compact JSON and writes it to `Path`.
pub fn Write_Text<T:Serialize + ?Sized>(
	Path:&Path,

	Value:&T,
) -> Result<(), String> {
	let Text = Tabular::JSON::Text(Value)?;

	crate::File::Write(Path, &Text)
}
