//! # Hosted::Dictionary: Dictionary.json surface-set loading
//!
//! ## Contract
//!
//! - `Surfaces(Value) -> BBTreeSet<String>` extracts the string `surfaces`
//!   entries leniently: a missing or mistyped array and non-string entries are
//!   ignored.
//! - `Checked(Value) -> Result<BBTreeSet<String>, String>` validates that
//!   `surfaces` is an array of strings, deduplicating and skipping empty names.
//! - `Read_Checked(Path) -> Result<BBTreeSet<String>, Error>` reads and parses
//!   `Dictionary.json`, then validates its `surfaces` array.
//! - `Read_Unchecked(Path) -> Result<BBTreeSet<String>, Error>` reads and
//!   parses `Dictionary.json`, then extracts `surfaces` leniently.
//! - Refuses unreadable, malformed or malformed-shape dictionaries with an
//!   `Error` carrying the exact underlying message (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Empty surface sets are returned, not refused; callers decide whether an
//!   empty dictionary is `Dictionary_Missing`.

use std::path::Path;

use bbtree::unsync::BBTreeSet;

use serde_json::Value;

/// A dictionary read, parse or shape failure.
pub enum Error {

	/// The file could not be read.
	Read(String),

	/// The file did not parse as JSON.
	Parse(String),

	/// The `surfaces` array was missing or held a non-string entry.
	Shape(String),
}

impl Error {

	/// The underlying failure message without a path prefix.
	pub fn Message(&self) -> &str {
		match self {
			Error::Read(Message) => Message,

			Error::Parse(Message) => Message,

			Error::Shape(Message) => Message,
		}
	}
}

/// Lenient `surfaces` extraction: missing/mistyped arrays and non-strings are
/// ignored.
pub fn Surfaces(Value:&Value) -> BBTreeSet<String> {

	Value
		.get("surfaces")
		.and_then(|Item| Item.as_array())
		.map(|Items| {
			Items
				.iter()
				.filter_map(|Item| Item.as_str().map(|Text| Text.to_string()))
				.collect()
		})
		.unwrap_or_default()
}

/// Validated `surfaces` extraction: a missing `surfaces` array or a non-string
/// entry refuses with the canonical message.
pub fn Checked(Value:&Value) -> Result<BBTreeSet<String>, String> {

	let Items = Value
		.get("surfaces")
		.and_then(|Item| Item.as_array())
		.ok_or_else(|| "missing `surfaces` array".to_string())?;

	let mut Out:BBTreeSet<String> = BBTreeSet::new();

	for Item in Items.iter() {
		let Name = Item
			.as_str()
			.ok_or_else(|| "`surfaces` entry is not a string".to_string())?;

		if !Name.is_empty() {
			Out.insert(Name.to_string());
		}
	}

	Ok(Out)
}

/// Reads `Path` and parses its JSON value.
fn Value_Of(Path:&Path) -> Result<Value, Error> {

	let Text = crate::File::Read(Path).map_err(Error::Read)?;

	crate::JSON::Parse(&Text).map_err(Error::Parse)
}

/// Reads `Dictionary.json` and validates its `surfaces` array.
pub fn Read_Checked(Path:&Path) -> Result<BBTreeSet<String>, Error> {

	let Value = Value_Of(Path)?;

	Checked(&Value).map_err(Error::Shape)
}

/// Reads `Dictionary.json` and extracts its `surfaces` entries leniently.
pub fn Read_Unchecked(Path:&Path) -> Result<BBTreeSet<String>, Error> {

	let Value = Value_Of(Path)?;

	Ok(Surfaces(&Value))
}
