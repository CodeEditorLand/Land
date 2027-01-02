//! # Hosted::File::Writes::Clear: empty a directory
//!
//! ## Contract
//!
//! - `Fn(<Dir>) -> Result<(), String>`: removes `<Dir>` if present, then
//!   recreates it empty.
//! - `MUST` treat a missing `<Dir>` as already clear, and refuse any other
//!   removal failure as `Err` naming the directory (mechanism: `match` on
//!   `ErrorKind::NotFound`).
//!
//! ## Limits
//!
//! - A stale tree is never hidden behind a successful recreate: a failed
//!   removal leaves the directory as it was and returns the error.

/// Removes `Dir` if present, then recreates it empty.
pub fn Fn(Dir: &Path) -> Result<(), String> {
	match std::fs::remove_dir_all(Dir) {
		Ok(()) => {},

		Err(Error) if Error.kind() == std::io::ErrorKind::NotFound => {},

		Err(Error) => {
			return Err(format!("remove {}: {Error}", Dir.display()));
		},
	}

	std::fs::create_dir_all(Dir)
		.map_err(|Error| format!("create {}: {Error}", Dir.display()))
}

use std::path::Path;
