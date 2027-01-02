//! # LibraryStore::Build::Manifest::Scan_Binary: measure a binary against forbidden tokens (plain Rust byte scan streamed in bounded chunks, no tool)

/// Measure a binary against forbidden tokens (plain Rust byte scan streamed in
/// bounded chunks, no tool).
pub fn Fn(File: &Path, Forbidden: &[String]) -> Result<Vec<String>, String> {
	let Needles: Vec<&str> = Forbidden.iter().map(String::as_str).collect();

	let (_, Found) =
		S!(Context(Scan_Token::Fn(File, &Needles), File.display()))?;

	let mut Hits: Vec<String> = Vec::new();

	for (Token, Present) in Forbidden.iter().zip(Found) {
		if !Token.is_empty() && Present {
			Hits.push(Token.clone());
		}
	}

	Ok(Hits)
}

use super::*;
