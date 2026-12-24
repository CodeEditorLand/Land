//! # LibraryStore::Build::Check::Run::Evidence::Mining_Replay: mine turns name candidates that exist
//!
//! ## Contract
//!
//! - `Fn(<Store>) -> Result<Vec<Diagnostic>, String>`: reports `Mining_Replay`
//!   for a `mine` turn whose `Wrote` names an absent `Candidate` id.
//!
//! ## Limits
//!
//! - Reads the `Turn` and `Candidate` rows.

/// Mine turns name candidates that exist.
pub fn Fn(Store:&Path) -> Result<Vec<Diagnostic>, String> {
	let mut Out:Vec<Diagnostic> = Vec::new();

	// A mine turn's written candidates must exist: the recorded round is
	// replayable against the Candidate table.
	let Candidates = S!(crate::Knowledge::Candidate::Read(Store) |> Default);

	for Turn in S!(crate::Knowledge::Turn::Read(Store) |> Default) {
		if Turn.Form != "mine" {
			continue;
		}

		for Wrote in &Turn.Wrote {
			if !Candidates.iter().any(|Each| Each.ID == *Wrote) {
				Out.push(One(
					"Mining_Replay",
					&format!("{}#{}", Turn.Session, Turn.Seq),
					"Error",
					&format!("mine turn wrote absent candidate `{Wrote}`"),
				));
			}
		}
	}

	Ok(Out)
}

use std::path::Path;

use super::super::super::super::Diagnostic::Struct as Diagnostic;
use super::super::super::super::One::Fn as One;
