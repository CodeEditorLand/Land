//! # Factory::Tree::Crate: nearest crate root
//!
//! ## Contract
//!
//! - `Fn(<File>) -> PathBuf`: the nearest ancestor directory with a
//!   `Cargo.toml`.
//!
//! ## Limits
//!
//! - Private to `Tree`; returns an empty path when none is found.

/// The nearest ancestor directory with a `Cargo.toml`.
pub(super) fn Fn(File: &Path) -> PathBuf {
	let mut Current = File.parent();

	while let Some(Directory) = Current {
		if Directory.join("Cargo.toml").is_file() {
			return Directory.to_path_buf();
		}

		Current = Directory.parent();
	}

	PathBuf::new()
}

use std::path::{Path, PathBuf};
