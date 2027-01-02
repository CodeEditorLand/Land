//! # TestSupport::SourceTree::Leaves: recursive router and module tree source leaves
//!
//! ## Contract
//!
//! - `Fn(<Root>, <Relative>) -> Vec<Leaf>`: collects `<Root>/<Relative>.rs` when
//!   present plus every `.rs` file under `<Root>/<Relative>/` recursively via
//!   `SourceTree::Walk`, sorted by path, reading each as UTF-8; unreadable
//!   entries are skipped.
//!
//! ## Limits
//!
//! - One filesystem walk keyed by the caller root and relative path; this is the
//!   single seam a derived `SourceInventory` can feed with leaf paths and hashes
//!   when that owner lands.

/// Collect the deterministic `.rs` router file and module tree leaves under `<Root>/<Relative>`.
pub fn Fn(Root: &Path, Relative: &str) -> Vec<Leaf> {
	let Base = Root.join(Relative);

	let mut Files = Vec::new();

	let File = Base.with_extension("rs");

	if File.is_file() {
		Files.push(File);
	}

	if Base.is_dir() {
		Files.extend(Walk::Fn(&Base, &["rs"], &[]));
	}

	Files.sort();

	let mut Out = Vec::new();

	for File in Files {
		let Ok(Text) = std::fs::read_to_string(&File) else {
			continue;
		};

		let Relative_Path = File
			.strip_prefix(Root)
			.unwrap_or(&File)
			.to_string_lossy()
			.replace('\\', "/");

		Out.push(Leaf { Path: Relative_Path, Text });
	}

	Out
}

use super::{Leaf, Walk};

use std::path::Path;
