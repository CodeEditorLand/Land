//! # Hosted::Walk::FilesAnyResult: recursive files reporting walk errors
//!
//! ## Contract
//!
//! - `Fn(<Dir>, <Extensions>) -> Result<Vec<PathBuf>, String>`: same filter as
//!   `FilesAnySkipping::Fn` (empty keeps all), but walk errors are returned.
//! - Refuses a walk error as `Err` with the walker's message (mechanism:
//!   `Result`/`map_err`).
//! - `MUST` return the listing sorted (mechanism: `sort`).
//!
//! ## Limits
//!
//! - Stops at the first walk error; it does not skip and continue.
//! - An extension is compared without the leading dot.

use std::path::{
	Path,
	PathBuf,
};

/// Recursively lists files under `Dir`, keeping any of `Extensions`; an empty
/// list keeps every file. Errors are returned rather than skipped.
pub fn Fn(Dir:&Path, Extensions:&[&str]) -> Result<Vec<PathBuf>, String> {
	let mut Out:Vec<PathBuf> = Vec::new();

	for Item in walkdir::WalkDir::new(Dir) {
		let Item = Item.map_err(|Error| Error.to_string())?;

		if !Item.file_type().is_file() {
			continue;
		}

		if !Extensions.is_empty()
			&& !Item
				.path()
				.extension()
				.and_then(|Each| Each.to_str())
				.is_some_and(|Each| Extensions.contains(&Each))
		{
			continue;
		}

		Out.push(Item.into_path());
	}

	Out.sort();

	Ok(Out)
}
