//! # Hosted::File::Reads::ResolveMarked: pick a directory by marker file
//!
//! ## Contract
//!
//! - `Fn(<Dir>, <Subdir>, <Markers>) -> PathBuf`: returns `<Dir>` when any
//!   marker file exists directly under it, else `<Dir>/<Subdir>` when any
//!   marker exists there, else `<Dir>`.
//! - `MUST` prefer the direct directory over the subdirectory (mechanism: the
//!   first `Has(Dir)` check).
//!
//! ## Limits
//!
//! - Marker files are checked with `is_file`; directories do not count.
//! - Does not walk parents above `<Dir>`.

/// Resolves the directory holding one of `Markers`: `Dir` itself when any
/// marker file exists directly under it, else `Dir/Subdir` when any marker
/// exists there, else `Dir`.
pub fn Fn(Dir: &Path, Subdir: &str, Markers: &[&str]) -> PathBuf {
	let Has =
		|Base: &Path| Markers.iter().any(|Name| Base.join(Name).is_file());

	if Has(Dir) {
		return Dir.to_path_buf();
	}

	let Nested = Dir.join(Subdir);

	if Has(&Nested) {
		return Nested;
	}

	Dir.to_path_buf()
}

use std::path::{Path, PathBuf};
