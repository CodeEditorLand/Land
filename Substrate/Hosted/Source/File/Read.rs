//! # Hosted::File::Reads::Read: read a file as UTF-8 text
//!
//! ## Contract
//!
//! - `Fn(<Path>) -> Result<String, String>`: reads UTF-8 text.
//! - Refuses an unreadable or non-UTF-8 file as `Err` naming the path and the
//!   OS error (mechanism: `Result`/`map_err`).
//!
//! ## Limits
//!
//! - Reads the whole file into memory.

/// Reads a file as UTF-8 text.
pub fn Fn(Path: &Path) -> Result<String, String> {
	std::fs::read_to_string(Path)
		.map_err(|Error| format!("read {}: {Error}", Path.display()))
}

use std::path::Path;
