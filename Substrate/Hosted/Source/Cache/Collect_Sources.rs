//! # Hosted::Cache::Collect_Sources: collect relative Rust source paths
//!
//! ## Contract
//!
//! - `Fn(Root, Directory, Out)`: recursively collects `.rs` files below
//!   `Directory` as slash-normalized paths relative to `Root`, skipping `Test`
//!   and `Tests` directories. Unreadable directories are ignored.
//!
//! ## Limits
//!
//! - Only `.rs` files; no symlink following policy beyond `read_dir`/`is_dir`.

use std::path::Path;

/// Collect `.rs` paths relative to `Root`, skipping `Test`/`Tests` trees.
pub fn Fn(Root:&Path, Directory:&Path, Out:&mut Vec<String>) {

	let Ok(Entries) = std::fs::read_dir(Directory) else {
		return;
	};

	for Entry in Entries.flatten() {
		let Path = Entry.path();

		let Name = Entry.file_name();

		let Name = Name.to_string_lossy();

		if Path.is_dir() {
			if Name == "Test" || Name == "Tests" {
				continue;
			}

			Fn(Root, &Path, Out);
		} else if Name.ends_with(".rs") {
			if let Ok(Relative) = Path.strip_prefix(Root) {
				Out.push(crate::Path::Slash::Fn(&Relative.to_string_lossy()));
			}
		}
	}
}
