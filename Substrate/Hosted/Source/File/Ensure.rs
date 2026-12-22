//! # Hosted::File::Ensure: create a directory and its parents
//!
//! ## Contract
//!
//! - `Fn(<Dir>) -> Result<(), String>`: creates the directory and missing
//!   parents.
//! - Refuses an unwritable path as `Err` with the OS error (mechanism:
//!   `Result`/`map_err`).
//!
//! ## Limits
//!
//! - Succeeds when the directory already exists.

use std::path::Path;

/// Creates `Dir` and any missing parents.
pub fn Fn(Dir:&Path) -> Result<(), String> {

	std::fs::create_dir_all(Dir).map_err(|Error| Error.to_string())
}
