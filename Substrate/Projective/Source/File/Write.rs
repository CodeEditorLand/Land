//! # Projective::File::Write: write one projection
//!
//! ## Contract
//!
//! - `Fn(<Dir>, <File>, <Text>) -> Result<PathBuf, String>` MUST write
//!   `<Dir>/Model/<File>` through `Hosted::File::Writes::WriteChanged::Fn` and MUST
//!   refuse an empty file name.
//!
//! ## Limits
//!
//! - File writing only; no rendering or gating.

/// Write one projection into `<Dir>/Model/<File>` through
/// `Hosted::File::Write_Changed`.
pub fn Fn(Dir: &Path, File: &str, Text: &str) -> Result<PathBuf, String> {
	if File.is_empty() {
		return Err(String::from("a model projection needs a file name"));
	}

	let At = Dir.join("Model").join(File);

	Hosted::File::Writes::WriteChanged::Fn(&At, Text)?;

	Ok(At)
}

use std::path::{Path, PathBuf};
