//! # Factory::Tree::Walk: collect files under a root
//!
//! ## Contract
//!
//! - `Fn(<Root>, <Directory>, <Files>) -> Result<(), String>`: collects every
//!   file under `Root` (Rust and assets), skipping symlinks and generated
//!   trees.
//!
//! ## Limits
//!
//! - Private to `Tree`; refuses unreadable directories with their path.

/// Collect every file under `Root` (Rust and assets).
pub(super) fn Fn(
	Root: &Path,

	Directory: &Path,

	Files: &mut Vec<PathBuf>,
) -> Result<(), String> {
	let Entries = fs::read_dir(Directory)
		.map_err(|Why| format!("{}: {Why}", Directory.display()))?;

	for Entry in Entries {
		let Entry =
			Entry.map_err(|Why| format!("{}: {Why}", Directory.display()))?;

		let Path = Entry.path();

		let Name = Entry.file_name().to_string_lossy().to_string();

		let File_Type = Entry
			.file_type()
			.map_err(|Why| format!("{}: {Why}", Path.display()))?;

		if File_Type.is_symlink() {
			continue;
		}

		if File_Type.is_dir() {
			if matches!(
				Name.as_str(),
				"Dependency"
					| "Target"
					| "target"
					| "Documentation"
					| "node_modules"
					| ".git"
					| "dist"
					| "build"
			) {
				continue;
			}

			super::Walk::Fn(Root, &Path, Files)?;

			continue;
		}

		let _ = Root;

		Files.push(Path);
	}

	Ok(())
}

use std::{
	fs,
	path::{Path, PathBuf},
};
