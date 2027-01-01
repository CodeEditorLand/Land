//! # Hosted::Cache::Collect_Sources: collect relative Rust source paths
//!
//! ## Contract
//!
//! - `Fn(Root, Directory, Out) -> Result<(), String>`: recursively collects
//!   `.rs` files below `Directory` as slash-normalized paths relative to
//!   `Root`, skipping `Test` and `Tests` directories. An unreadable directory
//!   or entry is refused as `<path>: <error>` so a caller can never key a stale
//!   cache on an input it failed to read.
//!
//! ## Limits
//!
//! - Only `.rs` files; path metadata follows symlinks, and an unreadable path's
//!   metadata is refused rather than treated as a non-source.

use std::path::Path;

/// Collect `.rs` paths relative to `Root`, skipping `Test`/`Tests` trees.
///
/// # Errors
///
/// Returns `<path>: <error>` when a directory cannot be read, one of its
/// entries cannot be enumerated or a path's metadata cannot be read.
pub fn Fn(
	Root: &Path,

	Directory: &Path,

	Out: &mut Vec<String>,
) -> Result<(), String> {
	let Entries = std::fs::read_dir(Directory)
		.map_err(|Why| format!("{}: {Why}", Directory.display()))?;

	for Entry in Entries {
		let Entry =
			Entry.map_err(|Why| format!("{}: {Why}", Directory.display()))?;

		let Path = Entry.path();

		let Name = Entry.file_name();

		let Name = Name.to_string_lossy();

		let Meta = std::fs::metadata(&Path)
			.map_err(|Why| format!("{}: {Why}", Path.display()))?;

		if Meta.is_dir() {
			if Name == "Test" || Name == "Tests" {
				continue;
			}

			Fn(Root, &Path, Out)?;
		} else if Name.ends_with(".rs") {
			let Some(Relative) = crate::Path::Relative::Fn(Root, &Path) else {
				return Err(format!(
					"{}: path is outside root",
					Path.display()
				));
			};

			Out.push(Relative);
		}
	}

	Ok(())
}
