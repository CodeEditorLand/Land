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
//! - A missing or unreadable directory: an empty list.

use std::path::{Path, PathBuf};

/// Recursively lists files under `Dir`, optionally keeping one extension.
pub fn Files(Dir:&Path, Extension:Option<&str>) -> Vec<PathBuf> {
	let mut Out:Vec<PathBuf> = walkdir::WalkDir::new(Dir)
		.into_iter()
		.filter_map(Result::ok)
		.filter(|Item| Item.file_type().is_file())
		.filter(|Item| match Extension {
			Some(Ext) => Item.path().extension().and_then(|Each| Each.to_str()) == Some(Ext),

			None => true,
		})
		.map(|Item| Item.into_path())
		.collect();

	Out.sort();

	Out
}

/// Lists the direct children of `Dir`, sorted.
pub fn Entries(Dir:&Path) -> Vec<PathBuf> {
	let Ok(Items) = std::fs::read_dir(Dir) else {
		return Vec::new();
	};

	let mut Out:Vec<PathBuf> = Items.flatten().map(|Item| Item.path()).collect();

	Out.sort();

	Out
}

/// Counts the direct child directories of `Dir`.
pub fn Directories(Dir:&Path) -> usize {
	Entries(Dir).iter().filter(|Item| Item.is_dir()).count()
}
