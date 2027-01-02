//! # LibraryStore::Runtime::Publish::Walk: every file under one root, in walk order; the caller sorts

/// Every file under one root, in walk order; the caller sorts.
pub(super) fn Fn(
	Base: &Path,

	One: &Path,

	Into: &mut Vec<std::path::PathBuf>,
) -> Result<(), String> {
	for Each in S!((std::fs::read_dir(One)) |> Context(One.display()))? {
		let Each = S!((Each) |> Context(One.display()))?;

		let Path = Each.path();

		if Path.is_dir() {
			Walk::Fn(Base, &Path, Into)?;
		} else {
			Into.push(Path);
		}
	}

	let _ = Base;

	Ok(())
}

use super::*;
