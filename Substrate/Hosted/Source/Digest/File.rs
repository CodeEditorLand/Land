//! # Hosted::Digest::File: SHA-256 digest of a file
//!
//! ## Contract
//!
//! - `Fn(<Path>) -> Result<String, String>`: reads the file's raw bytes and
//!   returns their lowercase SHA-256 hex digest; an unreadable path is refused
//!   as `<path>: <error>`.
//!
//! ## Limits
//!
//! - Digest only: does not read JSON, normalize line endings or verify a file
//!   format.

/// Lowercase SHA-256 hex digest of a file's raw bytes.
///
/// # Errors
///
/// Returns `<path>: <error>` when the file cannot be read.
pub fn Fn(Path:&Path) -> Result<String, String> {

	let Bytes = crate::File::Bytes::Fn(Path)
		.map_err(|Error| format!("{}: {Error}", Path.display()))?;

	Ok(super::Bytes::Fn(&Bytes))
}

use std::path::Path;
