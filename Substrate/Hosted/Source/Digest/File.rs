//! # Hosted::Digest::File: SHA-256 digest of a file
//!
//! ## Contract
//!
//! - `Fn(<Path>) -> Result<String, String>`: returns the lowercase SHA-256 hex
//!   digest of the file's raw bytes; an unreadable path is refused as `<path>:
//!   read <path>: <error>`.
//! - `MUST` return the same digest as `Bytes::Fn` over the raw file bytes for
//!   every call, cached or not. The opt-in metadata-validated digest memo
//!   (`LAND_DERIVER_CACHE=auto|verify`, default off) only skips re-reading a
//!   file whose size, mtime, ctime/change time and file id are unchanged; it
//!   never changes the digest text.
//!
//! ## Limits
//!
//! - Digest only: does not read JSON, normalize line endings or verify a file
//!   format.
//! - The fast path trusts filesystem metadata change signals; see
//!   `crate::Derivation::Incremental` for the trust model and the `verify` and
//!   `off` modes.

/// Lowercase SHA-256 hex digest of a file's raw bytes.
///
/// # Errors
///
/// Returns `<path>: read <path>: <error>` when the file cannot be read.
pub fn Fn(Path:&Path) -> Result<String, String> {

	crate::Derivation::Incremental::File_Digest_IO(Path)
		.map(|(SHA, _)| SHA)
		.map_err(|Error| {
			format!("{}: read {}: {Error}", Path.display(), Path.display())
		})
}

use std::path::Path;
