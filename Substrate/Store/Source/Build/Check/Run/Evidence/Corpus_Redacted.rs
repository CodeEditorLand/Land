//! # LibraryStore::Build::Check::Run::Evidence::Corpus_Redacted: recorded turns carry no personal path
//!
//! ## Contract
//!
//! - `Fn(<Store>) -> Result<Vec<Diagnostic>, String>`: reports
//!   `Corpus_Redacted` for a `Turn` whose args or output contain `/Users/`,
//!   `/home/` or a Windows `\Users\` path.
//!
//! ## Limits
//!
//! - Reads the `Turn` rows only.

/// Recorded turns carry no personal path.
pub fn Fn(Store:&Path) -> Result<Vec<Diagnostic>, String> {
	let mut Out:Vec<Diagnostic> = Vec::new();

	// A recorded turn is a corpus row: it must not carry a personal path.
	for Turn in S!(crate::Knowledge::Turn::Read(Store) |> Default) {
		let Personal = |Text:&str| {
			Text.contains("/Users/")
				|| Text.contains("/home/")
				|| Text.contains("\\Users\\")
		};

		let Leaks = Turn.Args.iter().any(|Each| Personal(Each))
			|| Personal(&Turn.Output);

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

use std::path::Path;

use super::super::super::super::Diagnostic::Struct as Diagnostic;
use super::super::super::super::One::Fn as One;
