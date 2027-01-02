//! # TestSupport::SourceTree::Walk: recursive source files under a directory
//!
//! ## Contract
//!
//! - `Fn(<Directory>, <Extension>) -> Vec<PathBuf>`: collects every file under
//!   `<Directory>` whose extension equals `<Extension>` (`""` matches every
//!   file), recursively, sorted by path; unreadable directories are skipped.
//!
//! ## Limits
//!
//! - Does not include a sibling `<Directory>.rs` router; use
//!   `SourceTree::Leaves` for the router-plus-tree view. A derived
//!   `SourceInventory` can replace this walk with path/hash rows.

/// Recursively collect files under `Directory` whose extension matches `Extension`, sorted by path.
pub fn Fn(Directory: &Path, Extension: &str) -> Vec<PathBuf> {
	let mut Files = Vec::new();

	let mut Stack = vec![Directory.to_path_buf()];

	while let Some(Dir) = Stack.pop() {
		let Ok(Entries) = std::fs::read_dir(&Dir) else {
			continue;
		};

		for Entry in Entries.flatten() {
			let Path = Entry.path();

			if Path.is_dir() {
				Stack.push(Path);
			} else if Extension.is_empty()
				|| Path.extension().and_then(|Ext| Ext.to_str())
					== Some(Extension)
			{
				Files.push(Path);
			}
		}
	}

	Files.sort();

	Files
}

use std::path::{Path, PathBuf};
