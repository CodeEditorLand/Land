//! # Hosted::Walk::FilesAnySkipping: recursive files with skipped directories
//!
//! ## Contract
//!
//! - `Fn(<Dir>, <Extensions>, <Skip>) -> Vec<PathBuf>`: recursive files keeping
//!   any of `<Extensions>` (empty keeps all), never descending into directory
//!   names in `<Skip>`.
//! - `MUST` return the listing sorted (mechanism: `sort`).
//!
//! ## Limits
//!
//! - Skips unreadable entries and yields no error.
//! - `Skip` matches directory names at any depth except the root itself.
//! - An extension is compared without the leading dot.

use std::path::{
	Path,
	PathBuf,
};

/// Recursively lists files under `Dir`, keeping any of `Extensions`; an empty
/// list keeps every file. Directory names in `Skip` are not descended into.
pub fn Fn(
	Dir:&Path,

	Extensions:&[&str],

	Skip:&[&str],
) -> Vec<PathBuf> {
	let mut Out:Vec<PathBuf> = walkdir::WalkDir::new(Dir)
		.into_iter()
		.filter_entry(|Item| {
			Item.depth() == 0
				|| !Item.file_type().is_dir()
				|| !Skip.contains(&Item.file_name().to_str().unwrap_or(""))
		})
		.filter_map(Result::ok)
		.filter(|Item| Item.file_type().is_file())
		.filter(|Item| {
			Extensions.is_empty()
				|| Item
					.path()
					.extension()
					.and_then(|Each| Each.to_str())
					.is_some_and(|Each| Extensions.contains(&Each))
		})
		.map(|Item| Item.into_path())
		.collect();

	Out.sort();

	Out
}
