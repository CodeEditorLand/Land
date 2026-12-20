//! # Hosted::Map: map-row reading and exact-row filtering
//!
//! ## Contract
//!
//! - `Read(Path) -> Result<Value, Error>` reads and parses `Map/Mountain.json`.
//! - `Rows(Value) -> Option<&[Value]>` returns the `files` array when present.
//! - `Match(Row) -> &str` returns the row's `match` field, defaulting to
//!   `none`.
//! - `Field(Row, Key) -> Option<&str>` returns a string row field.
//! - `Exact(Rows) -> Iterator<Item=&Value>` yields only rows whose `match` is
//!   `exact`.
//! - `Fields(Row) -> Iterator<Item=&str>` yields the string `candidate`,
//!   `surface` and `tile` fields.
//! - Refuses unreadable or malformed map files with an `Error` carrying the
//!   exact underlying message (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Does not require a `files` array; callers decide whether a missing array
//!   is an error or an empty map.

use std::path::Path;

use serde_json::Value;

/// A map read or parse failure.
pub enum Error {

	/// The file could not be read.
	Read(String),

	/// The file did not parse as JSON.
	Parse(String),
}

impl Error {

	/// The underlying failure message without a path prefix.
	pub fn Message(&self) -> &str {
		match self {
			Error::Read(Message) => Message,

			Error::Parse(Message) => Message,
		}
	}
}

/// Reads and parses a map file.
pub fn Read(Path:&Path) -> Result<Value, Error> {

	let Text = crate::File::Read(Path).map_err(Error::Read)?;

	crate::JSON::Parse(&Text).map_err(Error::Parse)
}

/// The `files` array of a map value, when present and an array.
pub fn Rows(Value:&Value) -> Option<&[Value]> {

	Value
		.get("files")
		.and_then(|Item| Item.as_array())
		.map(|Rows| Rows.as_slice())
}

/// The row's `match` kind, defaulting to `none`.
pub fn Match(Row:&Value) -> &str {

	Row.get("match").and_then(|Item| Item.as_str()).unwrap_or("none")
}

/// A string row field.
pub fn Field<'a>(Row:&'a Value, Key:&str) -> Option<&'a str> {

	Row.get(Key).and_then(|Item| Item.as_str())
}

/// Rows whose `match` is `exact`.
pub fn Exact<'a>(Rows:&'a [Value]) -> impl Iterator<Item = &'a Value> + 'a {

	Rows.iter().filter(|Row| Match(*Row) == "exact")
}

/// The string `candidate`, `surface` and `tile` fields of a row.
pub fn Fields<'a>(Row:&'a Value) -> impl Iterator<Item = &'a str> + 'a {

	["candidate", "surface", "tile"]
		.into_iter()
		.filter_map(move |Key| Field(Row, Key))
}
