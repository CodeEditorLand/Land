//! # Hosted::Map::Read: read and parse a map file
//!
//! ## Contract
//!
//! - `Fn(<Path>) -> Result<Value, Error::MapErrorEnum>`: reads and parses
//!   `Map/Mountain.json`.
//! - Refuses an unreadable file as `Error::MapErrorEnum::Read` and a parse
//!   failure as `Error::MapErrorEnum::Parse` (mechanism: `Result`/`map_err`).
//!
//! ## Limits
//!
//! - Does not validate the map shape; callers use `Rows::Fn` and friends.
//! - Reads the whole file into memory.

/// Reads and parses a map file.
pub fn Fn(Path: &Path) -> Result<Value, super::Error::MapErrorEnum> {
	crate::JSON::Parse::Fn(
		&crate::File::Reads::Read::Fn(Path)
			.map_err(super::Error::MapErrorEnum::Read)?,
	)
	.map_err(super::Error::MapErrorEnum::Parse)
}

use std::path::Path;

use serde_json::Value;
