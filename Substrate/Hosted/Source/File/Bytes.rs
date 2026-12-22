//! # Hosted::File::Bytes: read a file as raw bytes
//!
//! ## Contract
//!
//! - `Fn(<Path>) -> Result<Vec<u8>, String>`: reads raw bytes.
//! - Refuses an unreadable file as `Err` with the OS error (mechanism:
//!   `Result`/`map_err`).
//!
//! ## Limits
//!
//! - Reads the whole file into memory.

use std::path::Path;

/// Reads a file as bytes.
pub fn Fn(Path:&Path) -> Result<Vec<u8>, String> {

	std::fs::read(Path).map_err(|Error| Error.to_string())
}
