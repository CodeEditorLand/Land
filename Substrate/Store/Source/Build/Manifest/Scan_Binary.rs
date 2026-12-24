//! # LibraryStore::Build::Manifest::Scan_Binary

use super::*;

/// Measure a binary against forbidden tokens (plain Rust byte scan, no tool).
pub fn Fn(
	File:&Path,

	Forbidden:&[String],
) -> Result<Vec<String>, String> {
	let Bytes = S!(Context(std::fs::read(File), File.display()))?;

	let mut Hits:Vec<String> = Vec::new();

	for Token in Forbidden {
		if Token.is_empty() {
			continue;
		}

		let Needle = Token.as_bytes();

		if Bytes.windows(Needle.len()).any(|Each| Each == Needle) {
			Hits.push(Token.clone());
		}
	}

	Ok(Hits)
}
