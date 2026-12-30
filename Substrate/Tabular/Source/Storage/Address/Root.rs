//! # Tabular::Storage::Address::Root: Root

/// The Land root for one store: the nearest ancestor holding `Element` and
/// `Substrate`.
pub fn Fn(Store:&Path) -> Result<PathBuf, String> {

	let Absolute = Absolute(Store)?;

	let Start = Absolute
		.parent()
		.map(Path::to_path_buf)
		.unwrap_or_else(|| Absolute.clone());

	for Each in Start.ancestors() {
		if Each.join("Element").is_dir() && Each.join("Substrate").is_dir() {
			return Ok(Each.to_path_buf());
		}
	}

	// A store outside the workspace - a test fixture, a scratch store - is its
	// own the fixture's tree sits beside its store, which is the same relation
	// the real workspace has, one level deeper.
	Ok(Start)
}

use std::path::{Component, Path, PathBuf};

use crate::Storage::Address::Absolute::Fn as Absolute;
