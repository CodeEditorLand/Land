//! # Hosted::Dictionary::Value: one dictionary file as a parsed JSON value
//!
//! ## Contract
//!
//! - `Fn(<Path>) -> Result<Value, Error::DictionaryErrorEnum>`: reads `<Path>`
//!   and parses its JSON value.
//! - Refuses an unreadable file as `Error::DictionaryErrorEnum::Read` and a
//!   parse failure as `Error::DictionaryErrorEnum::Parse` (mechanism:
//!   `Result`/`map_err`).
//!
//! ## Limits
//!
//! - Does not validate the shape: the caller chooses `Checked::Fn` or
//!   `Surfaces::Fn`.
//! - Reads the whole file into memory.

/// Reads `Path` and parses its JSON value.
pub fn Fn(Path: &Path) -> Result<Value, super::Error::DictionaryErrorEnum> {
	crate::JSON::Parse::Fn(
		&crate::File::Reads::Read::Fn(Path)
			.map_err(super::Error::DictionaryErrorEnum::Read)?,
	)
	.map_err(super::Error::DictionaryErrorEnum::Parse)
}

use std::path::Path;

use serde_json::Value;
