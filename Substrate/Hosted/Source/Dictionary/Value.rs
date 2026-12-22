//! # Hosted::Dictionary::Value: one dictionary file as a parsed JSON value
//!
//! ## Contract
//!
//! - `Fn(<Path>) -> Result<Value, Error::Enum>`: reads `<Path>` and parses its
//!   JSON value.
//! - Refuses an unreadable file as `Error::Enum::Read` and a parse failure as
//!   `Error::Enum::Parse` (mechanism: `Result`/`map_err`).
//!
//! ## Limits
//!
//! - Does not validate the shape: the caller chooses `Checked::Fn` or
//!   `Surfaces::Fn`.
//! - Reads the whole file into memory.

use std::path::Path;

use serde_json::Value;

/// Reads `Path` and parses its JSON value.
pub fn Fn(Path:&Path) -> Result<Value, super::Error::Enum> {
	let Text = crate::File::Read::Fn(Path).map_err(super::Error::Enum::Read)?;

	crate::JSON::Parse::Fn(&Text).map_err(super::Error::Enum::Parse)
}
