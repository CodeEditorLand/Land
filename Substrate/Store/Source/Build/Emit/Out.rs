//! # LibraryStore::Build::Emit::Out

/// Write a generated file into `OUT_DIR`, only when its bytes differ.
pub fn Fn(File:&str, Text:&str) -> Result<PathBuf, String> {

	let Directory =
		S!(Context(std::env::var("OUT_DIR"), "OUT_DIR is not set"))?;

	Out_At::Fn(Path::new(&Directory), File, Text)
}

use super::*;
