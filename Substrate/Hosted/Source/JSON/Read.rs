//! # Hosted::JSON::Read: read and parse a JSON file
//!
//! ## Contract
//!
//! - `Fn(<Path>) -> Result<Value, String>`: reads via `File::Read` and parses
//!   with `Parse::Fn`.
//! - Refuses an unreadable file or malformed JSON as `Err` (mechanism:
//!   `Result`).
//!
//! ## Limits
//!
//! - Reads the whole file into memory.
//! - No schema validation.

use std::path::Path;

use serde_json::Value;

/// Reads and parses a JSON file.
pub fn Fn(Path:&Path) -> Result<Value, String> {

	let Text = crate::File::Read::Fn(Path)?;

	super::Parse::Fn(&Text)
}
