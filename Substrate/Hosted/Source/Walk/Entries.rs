//! # Hosted::Walk::Entries: direct children of a directory, sorted
//!
//! ## Contract
//!
//! - `Fn(<Dir>) -> Vec<PathBuf>`: direct children, sorted; a missing or
//!   unreadable directory yields an empty list (mechanism: `let Ok(...) else`).
//! - `MUST` return the listing sorted (mechanism: `sort`).
//!
//! ## Limits
//!
//! - Skips unreadable entries; returns both files and directories.
//! - Does not recurse.

use std::path::{
	Path,
	PathBuf,
};

/// Lists the direct children of `Dir`, sorted.
pub fn Fn(Dir:&Path) -> Vec<PathBuf> {
	let Ok(Items) = std::fs::read_dir(Dir) else {
		return Vec::new();
	};

	let mut Out:Vec<PathBuf> =
		Items.flatten().map(|Item| Item.path()).collect();

	Out.sort();

	Out
}
