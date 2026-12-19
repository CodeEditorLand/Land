//! # Hosted::JSON: JSON file reads and writes (serde_json over Tabular::JSON)
//!
//! ## What this is
//!
//! One owner for JSON files: `Read`/`Read_Optional` parse a file with
//! `Tabular::JSON`, `Write` renders pretty JSON and writes it through
//! `Hosted::File`, `Write_Text` renders compact JSON, and `Parse` exposes the
//! shared parser for JSON already in memory.
//!
//! ## What it refuses
//!
//! - Unreadable, unparsable or unwritable JSON: returned as `Err`.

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
