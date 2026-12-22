//! # Hosted::File::WriteChangedBytes: write bytes and report change
//!
//! ## Contract
//!
//! - `Fn(<Path>, <Bytes>) -> Result<bool, String>`: creates parent directories
//!   and writes `Bytes` to `Path` when they differ; answers whether the file
//!   changed.
//! - `MUST` skip the write when existing bytes equal `Bytes` (mechanism: the
//!   `Existing == Bytes` early return).
//!
//! ## Limits
//!
//! - Creates parent directories even when the parent is the current directory
//!   (skips an empty parent).
//! - Error text names the path or parent directory.

use std::path::Path;

/// Creates parent directories and writes `Bytes` to `Path` when they differ;
/// answers whether the file changed.
pub fn Fn(Path:&Path, Bytes:&[u8]) -> Result<bool, String> {

	match std::fs::read(Path) {
		Ok(Existing) if Existing == Bytes => {
			return Ok(false);
		},

		_ => {},
	}

	if let Some(Parent) = Path.parent() {
		if !Parent.as_os_str().is_empty() {
			std::fs::create_dir_all(Parent)
				.map_err(|Error| format!("{}: {Error}", Parent.display()))?;
		}
	}

	std::fs::write(Path, Bytes)
		.map_err(|Error| format!("{}: {Error}", Path.display()))?;

	Ok(true)
}
