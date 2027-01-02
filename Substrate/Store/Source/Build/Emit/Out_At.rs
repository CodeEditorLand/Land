//! # LibraryStore::Build::Emit::Out_At: write a generated file into `Dir` (created when missing), only when its bytes differ

/// Write a generated file into `Dir` (created when missing), only when its
/// bytes differ. A consumer that keeps its generated files in a
/// source-tree `Generated` directory calls this instead of `Out`.
pub fn Fn(Dir: &Path, File: &str, Text: &str) -> Result<PathBuf, String> {
	let At = Dir.join(File);

	Hosted::File::Writes::WriteChanged::Fn(&At, Text)?;

	Ok(At)
}

use super::*;
