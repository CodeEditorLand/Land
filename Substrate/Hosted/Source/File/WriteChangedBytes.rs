//! # Hosted::File::Writes::WriteChangedBytes: write bytes atomically and report change
//!
//! ## Contract
//!
//! - `Fn(<Path>, <Bytes>) -> Result<bool, String>`: creates parent directories
//!   and writes `Bytes` to `Path` through `Hosted::File::Writes::WriteAtomicBytes::Fn`
//!   (unique sibling temporary + rename) when they differ; answers whether the
//!   file changed.
//! - `MUST` compare the existing bytes in bounded chunks before writing and
//!   skip the write when they equal `Bytes` (mechanism: the streaming
//!   `Hosted::File::Writes::Same::Fn` early return), so a large unchanged target is
//!   never buffered whole in memory; `WriteChanged::Fn` delegates here.
//!
//! ## Limits
//!
//! - Creates parent directories even when the parent is the current directory
//!   (skips an empty parent).
//! - Error text names the path or parent directory.

/// Creates parent directories and writes `Bytes` to `Path` when they differ;
/// answers whether the file changed.
pub fn Fn(Path: &Path, Bytes: &[u8]) -> Result<bool, String> {
	if super::Same::Fn(Path, Bytes) {
		return Ok(false);
	}

	super::WriteAtomicBytes::Fn(Path, Bytes)?;

	Ok(true)
}

use std::path::Path;
