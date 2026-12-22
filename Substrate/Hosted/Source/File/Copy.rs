//! # Hosted::File::Copy: copy a file, creating the destination parent
//!
//! ## Contract
//!
//! - `Fn(<From>, <To>) -> Result<(), String>`: creates the destination parent,
//!   then copies.
//! - Refuses an unwritable parent or copy failure as `Err` (mechanism:
//!   `Result`).
//!
//! ## Limits
//!
//! - Does not preserve permissions metadata beyond `std::fs::copy`.

use std::path::Path;

/// Copies `From` to `To`, creating the destination parent.
pub fn Fn(From:&Path, To:&Path) -> Result<(), String> {

	if let Some(Parent) = To.parent() {
		if !Parent.as_os_str().is_empty() {
			std::fs::create_dir_all(Parent)
				.map_err(|Error| Error.to_string())?;
		}
	}

	std::fs::copy(From, To).map(|_| ()).map_err(|Error| Error.to_string())
}
