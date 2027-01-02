//! # LibraryStore::Foundation::Spec::Emit: render and write `Substrate/Store/Model/Requirement.md`

/// Render and write `Substrate/Store/Model/Requirement.md`.
pub fn Fn(CrateDir: &Path, Revision: &str) -> Result<PathBuf, String> {
	let Row = Record::Fn();

	Projective::File::Write::Fn(
		CrateDir,
		"Requirement.md",
		&Model::Requirement::Fn("Store", Revision, &Row),
	)
}

use super::*;
