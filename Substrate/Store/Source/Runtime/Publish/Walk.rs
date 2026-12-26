//! # LibraryStore::Runtime::Publish::Walk

/// Every file under one root, in walk order; the caller sorts.
pub(super) fn Fn(
	Base:&Path,

	One:&Path,

	Into:&mut Vec<std::path::PathBuf>,
) -> Result<(), String> {

	for Each in std::fs::read_dir(One)
		.map_err(|Problem| format!("{}: {Problem}", One.display()))?
	{
		let Each =
			Each.map_err(|Problem| format!("{}: {Problem}", One.display()))?;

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
