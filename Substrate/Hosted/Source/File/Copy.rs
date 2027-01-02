//! # Hosted::File::Writes::Copy: copy a file, creating the destination parent
//!
//! ## Contract
//!
//! - `Fn(<From>, <To>) -> Result<(), String>`: creates the destination parent,
//!   then copies.
//! - Refuses an unwritable parent or copy failure as `Err` naming the failing
//!   path(s) and the OS error (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Does not preserve permissions metadata beyond `std::fs::copy`.

/// Copies `From` to `To`, creating the destination parent.
pub fn Fn(From: &Path, To: &Path) -> Result<(), String> {
	if let Some(Parent) = To.parent() {
		if !Parent.as_os_str().is_empty() {
			std::fs::create_dir_all(Parent).map_err(|Error| {
				format!("create directory {}: {Error}", Parent.display())
			})?;
		}
	}

	std::fs::copy(From, To).map(|_| ()).map_err(|Error| {
		format!("copy {} to {}: {Error}", From.display(), To.display())
	})
}

use std::path::Path;
