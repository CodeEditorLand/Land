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

	crate::JSON::Parse::Fn(
		&crate::File::Read::Fn(Path).map_err(super::Error::Enum::Read)?,
	)
	.map_err(super::Error::Enum::Parse)
}
