//! # Hosted::Digest: SHA-256 file and byte digests
//!
//! ## Contract
//!
//! - `File(<Path>) -> Result<String, String>`: reads the file's raw bytes and
//!   returns their lowercase SHA-256 hex digest; an unreadable path is refused
//!   as `<path>: <error>`.
//! - `Bytes(<Bytes>) -> String`: returns the lowercase SHA-256 hex digest of
//!   the given bytes.
//! - `MUST` produce the same text for the same bytes on every call.
//!
//! ## Limits
//!
//! - Digest only: callers compare the hex text; this module does not read JSON,
//!   normalize line endings or verify a file format.
//! - Hashing uses `sha2`; the digest is not keyed or salted.

use std::path::Path;

/// Lowercase SHA-256 hex digest of a file's raw bytes.
///
/// # Errors
///
/// Returns `<path>: <error>` when the file cannot be read.
pub fn File(Path:&Path) -> Result<String, String> {

	let Bytes = crate::File::Bytes::Fn(Path)
		.map_err(|Error| format!("{}: {Error}", Path.display()))?;

	Ok(Bytes_Fn(&Bytes))
}

/// Lowercase SHA-256 hex digest of `Bytes`.
pub fn Bytes_Fn(Bytes:&[u8]) -> String {

	use sha2::Digest as _;

	let Hash = sha2::Sha256::digest(Bytes);

	crate::Hex::Fn(&Hash)
}
