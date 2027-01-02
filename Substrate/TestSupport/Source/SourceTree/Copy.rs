//! # TestSupport::SourceTree::Copy: copy one source file between paths
//!
//! ## Contract
//!
//! - `Fn(<From>, <To>)`: creates `<To>`'s parent directories, copies `<From>`
//!   to `<To>` and panics with both paths on an I/O failure.
//!
//! ## Limits
//!
//! - One file only; directories use `SourceTree::Copy_Directory::Fn`.

/// Copy one file between paths, creating the destination parent and panicking
/// on failure.
pub fn Fn(From: &Path, To: &Path) {
	if let Some(Parent) = To.parent() {
		std::fs::create_dir_all(Parent).expect("create copy directory");
	}

	std::fs::copy(From, To).unwrap_or_else(|Why| {
		panic!("copy {} -> {}: {Why}", From.display(), To.display())
	});
}

use std::path::Path;
