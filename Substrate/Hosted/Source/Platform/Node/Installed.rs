//! # Hosted::Platform::Node::Installed: the vendored Node majors provisioned for the host
//!
//! ## Contract
//!
//! - `Fn(Node_Root) -> Vec<u32>`: the numeric major directories under
//!   `Node_Root` whose host executable exists, sorted ascending and
//!   duplicate-free; a non-numeric directory is ignored.
//!
//! ## Limits
//!
//! - Reads only the direct children of `Node_Root`; never checks `Cache.json`
//!   or downloads a runtime.

/// The numeric Node majors installed under `Node_Root`, sorted ascending. A
/// major counts only when its directory holds the host Node executable; a
/// non-numeric directory is ignored.
pub fn Fn(Node_Root: &Path) -> Vec<u32> {
	let mut Majors: Vec<u32> = crate::Walk::Entries::Fn(Node_Root)
		.into_iter()
		.filter_map(|Entry| {
			let Name = Entry.file_name()?.to_string_lossy().to_string();

			let Major = Name.parse::<u32>().ok()?;

			match super::Executable::Fn(Node_Root, &Name).is_file() {
				true => Some(Major),

				false => None,
			}
		})
		.collect();

	Majors.sort_unstable();

	Majors.dedup();

	Majors
}

use std::path::Path;
