//! # Hosted::Walk: directory listing and recursive file walking (walkdir)
//!
//! ## What this is
//!
//! One owner for directory traversal: `Files` walks a tree with `walkdir` and
//! returns sorted file paths (optionally filtered by extension), `Entries`
//! lists the direct children of a directory, and `Directories` counts direct
//! child directories. Every listing is sorted so callers get a deterministic
//! order without re-sorting.
//!
//! ## What it refuses
//!
//! - `Files`/`Files_Any`/`Files_Any_Skipping` MUST walk a tree and return
//!   sorted file paths, optionally filtered by extensions and skipped
//!   directories; `Entries` MUST list direct children sorted and `Directories`
//!   MUST count direct child directories.
//! - A missing or unreadable directory MUST yield an empty list.

use std::path::{Path, PathBuf};

/// Recursively lists files under `Dir`, optionally keeping one extension.
pub fn Files(Dir:&Path, Extension:Option<&str>) -> Vec<PathBuf> {
	match Extension {
		Some(Ext) => Files_Any(Dir, &[Ext]),

		None => Files_Any(Dir, &[]),
	}
}

/// Recursively lists files under `Dir`, keeping any of `Extensions`; an empty
/// list keeps every file. Directory names in `Skip` are not descended into.
pub fn Files_Any_Skipping(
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

/// Recursively lists files under `Dir`, keeping any of `Extensions`; an empty
/// list keeps every file. Errors are returned rather than skipped.
pub fn Files_Any_Result(
	Dir:&Path,

	Extensions:&[&str],
) -> Result<Vec<PathBuf>, String> {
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

/// Recursively lists files under `Dir`, keeping any of `Extensions`; an empty
/// list keeps every file.
pub fn Files_Any(Dir:&Path, Extensions:&[&str]) -> Vec<PathBuf> {
	Files_Any_Skipping(Dir, Extensions, &[])
}

/// Lists the direct children of `Dir`, sorted.
pub fn Entries(Dir:&Path) -> Vec<PathBuf> {
	let Ok(Items) = std::fs::read_dir(Dir) else {
		return Vec::new();
	};

	let mut Out:Vec<PathBuf> =
		Items.flatten().map(|Item| Item.path()).collect();

	Out.sort();

	Out
}

/// Counts the direct child directories of `Dir`.
pub fn Directories(Dir:&Path) -> usize {
	Entries(Dir).iter().filter(|Item| Item.is_dir()).count()
}
