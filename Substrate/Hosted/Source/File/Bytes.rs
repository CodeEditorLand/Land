//! # Hosted::File::Reads::Bytes: read a file as raw bytes
//!
//! ## Contract
//!
//! - `Fn(<Path>) -> Result<Vec<u8>, String>`: reads raw bytes.
//! - Refuses an unreadable file as `Err` naming the path and the OS error
//!   (mechanism: `Result`/`map_err`).
//!
//! ## Limits
//!
//! - Reads the whole file into memory.

/// Reads a file as bytes.
pub fn Fn(Path: &Path) -> Result<Vec<u8>, String> {
	std::fs::read(Path)
		.map_err(|Error| format!("read {}: {Error}", Path.display()))
}

use std::path::Path;
