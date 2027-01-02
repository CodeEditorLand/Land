//! # Hosted::File::Writes::Ensure: create a directory and its parents
//!
//! ## Contract
//!
//! - `Fn(<Dir>) -> Result<(), String>`: creates the directory and missing
//!   parents.
//! - Refuses an unwritable path as `Err` naming the directory and the OS error
//!   (mechanism: `Result`/`map_err`).
//!
//! ## Limits
//!
//! - Succeeds when the directory already exists.

/// Creates `Dir` and any missing parents.
pub fn Fn(Dir: &Path) -> Result<(), String> {
	std::fs::create_dir_all(Dir)
		.map_err(|Error| format!("create directory {}: {Error}", Dir.display()))
}

use std::path::Path;
