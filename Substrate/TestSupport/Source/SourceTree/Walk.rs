//! # TestSupport::SourceTree::Walk: recursive source files under a directory
//!
//! ## Contract
//!
//! - `Fn(<Directory>, <Extensions>, <Exclude>) -> Vec<PathBuf>`: collects every
//!   file under `<Directory>` whose extension equals any `<Extensions>` entry
//!   (`""` matches every file), recursively, skipping directories whose name is
//!   in `<Exclude>`, sorted by path; unreadable directories are skipped.
//!
//! ## Limits
//!
//! - Does not include a sibling `<Directory>.rs` router; use
//!   `SourceTree::Leaves` for the router-plus-tree view. A derived
//!   `SourceInventory` can replace this walk with path/hash rows.

/// Recursively collect files under `Directory` matching `Extensions`, skipping `Exclude` directories, sorted by path.
pub fn Fn(Directory: &Path, Extensions: &[&str], Exclude: &[&str]) -> Vec<PathBuf> {
	let mut Files = Vec::new();

	let mut Stack = vec![Directory.to_path_buf()];

	while let Some(Dir) = Stack.pop() {
		let Ok(Entries) = std::fs::read_dir(&Dir) else {
			continue;
		};

		for Entry in Entries.flatten() {
			let Path = Entry.path();

			if Path.is_dir() {
				let Skipped = Path
					.file_name()
					.and_then(|Each| Each.to_str())
					.is_some_and(|Name| Exclude.contains(&Name));

				if !Skipped {
					Stack.push(Path);
				}
			} else {
				let Matches = Extensions.iter().any(|Each| Each.is_empty())
					|| Path.extension().and_then(|Ext| Ext.to_str()).is_some_and(
						|Ext| Extensions.iter().any(|Each| *Each == Ext),
					);

				if Matches {
					Files.push(Path);
				}
			}
		}
	}

	Files.sort();

	Files
}

use std::path::{Path, PathBuf};
