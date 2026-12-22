//! # Hosted::File::Clear: empty a directory
//!
//! ## Contract
//!
//! - `Fn(<Dir>) -> Result<(), String>`: removes `<Dir>` if present, then
//!   recreates it empty.
//! - `MUST` discard the error from removing the old directory (mechanism: `let
//!   _ = remove_dir_all`).
//!
//! ## Limits
//!
//! - A removal failure is silently ignored; only the recreate can fail.

use std::path::Path;

/// Removes `Dir` if present, then recreates it empty.
pub fn Fn(Dir:&Path) -> Result<(), String> {

	let _ = std::fs::remove_dir_all(Dir);

	std::fs::create_dir_all(Dir).map_err(|Error| Error.to_string())
}
