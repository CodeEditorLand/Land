//! # Store::Check::Run::Corpus_Redacted: recorded turns carry no personal path
//!
//! ## Contract
//!
//! - `Fn(<Store>) -> Result<Vec<Diagnostic>, String>`: reports
//!   `Corpus_Redacted` for a `Turn` whose args or output contain `/Users/` or
//!   `/home/`.
//!
//! ## Limits
//!
//! - Reads the `Turn` rows only.

use std::path::Path;

use super::super::{Diagnostic, One};

/// Recorded turns carry no personal path.
pub fn Fn(Store:&Path) -> Result<Vec<Diagnostic>, String> {
	let mut Out:Vec<Diagnostic> = Vec::new();

	// A recorded turn is a corpus row: it must not carry a personal path.
	for Turn in S!(crate::Turn::Read(Store) |> Default) {
		let Leaks =
			Turn.Args.iter().any(|Each| {
				Each.contains("/Users/") || Each.contains("/home/")
			}) || Turn.Output.contains("/Users/")
				|| Turn.Output.contains("/home/");

		if Leaks {
			Out.push(One(
				"Corpus_Redacted",
				&format!("{}#{}", Turn.Session, Turn.Seq),
				"Error",
				"recorded turn carries a personal path",
			));
		}
	}

	Ok(Out)
}
