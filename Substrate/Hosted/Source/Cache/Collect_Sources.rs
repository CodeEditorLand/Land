//! # Hosted::Cache::Collect_Sources: collect relative Rust source paths
//!
//! ## Contract
//!
//! - `Fn(Root, Directory, Out) -> Result<(), String>`: recursively collects
//!   `.rs` files below `Directory` as slash-normalized paths relative to
//!   `Root`, skipping `Test` and `Tests` directories. An unreadable directory
//!   or entry is refused as `<path>: <error>` so a caller can never key a
//!   stale cache on an input it failed to read.
//!
//! ## Limits
//!
//! - Only `.rs` files; no symlink following policy beyond `read_dir`/`is_dir`.

use std::path::Path;

/// Collect `.rs` paths relative to `Root`, skipping `Test`/`Tests` trees.
///
/// # Errors
///
/// Returns `<path>: <error>` when a directory cannot be read or one of its
/// entries cannot be enumerated.
pub fn Fn(
	Root:&Path,

	Directory:&Path,

	Out:&mut Vec<String>,
) -> Result<(), String> {
	let Entries = std::fs::read_dir(Directory)
		.map_err(|Why| format!("{}: {Why}", Directory.display()))?;

	for Entry in Entries {
		let Entry = Entry
			.map_err(|Why| format!("{}: {Why}", Directory.display()))?;

		let Path = Entry.path();

		let Name = Entry.file_name();

		let Name = Name.to_string_lossy();

		if Path.is_dir() {
			if Name == "Test" || Name == "Tests" {
				continue;
			}

			Fn(Root, &Path, Out)?;
		} else if Name.ends_with(".rs") {
			let Relative = Path
				.strip_prefix(Root)
				.map_err(|Why| format!("{}: {Why}", Path.display()))?;

			Out.push(crate::Path::Slash::Fn(&Relative.to_string_lossy()));
		}
	}

	Ok(())
}
