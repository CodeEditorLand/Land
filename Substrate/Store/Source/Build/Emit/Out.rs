//! # LibraryStore::Build::Emit::Out: write a generated file into `OUT_DIR`, only when its bytes differ

/// Write a generated file into `OUT_DIR`, only when its bytes differ.
pub fn Fn(File: &str, Text: &str) -> Result<PathBuf, String> {
	let Directory = Hosted::Environment::Typed::ReadOutDirectory()
		.ok_or_else(|| "OUT_DIR is not set".to_string())?;

	Out_At::Fn(Path::new(&Directory), File, Text)
}

use super::*;
