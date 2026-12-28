//! # Hosted::File::WriteChangedBytes: write bytes atomically and report change
//!
//! ## Contract
//!
//! - `Fn(<Path>, <Bytes>) -> Result<bool, String>`: creates parent directories
//!   and writes `Bytes` to `Path` through `Hosted::File::WriteAtomicBytes::Fn`
//!   (unique sibling temporary + rename) when they differ; answers whether the
//!   file changed.
//! - `MUST` skip the write when existing bytes equal `Bytes` (mechanism: the
//!   `Existing == Bytes` early return); `WriteChanged::Fn` and
//!   `WriteChangedAtomic::Fn` delegate here.
//!
//! ## Limits
//!
//! - Creates parent directories even when the parent is the current directory
//!   (skips an empty parent).
//! - Error text names the path or parent directory.

/// Creates parent directories and writes `Bytes` to `Path` when they differ;
/// answers whether the file changed.
pub fn Fn(Path:&Path, Bytes:&[u8]) -> Result<bool, String> {

	match std::fs::read(Path) {
		Ok(Existing) if Existing == Bytes => {
			return Ok(false);
		},

		_ => {},
	}

	super::WriteAtomicBytes::Fn(Path, Bytes)?;

	Ok(true)
}

use std::path::Path;
