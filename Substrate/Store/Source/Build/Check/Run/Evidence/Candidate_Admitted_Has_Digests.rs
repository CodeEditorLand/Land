//! # LibraryStore::Build::Check::Run::Evidence::Candidate_Admitted_Has_Digests: admitted candidates carry provenance
//!
//! ## Contract
//!
//! - `Fn(<Store>) -> Result<Vec<Diagnostic>, String>`: reports
//!   `Candidate_Admitted_Has_Digests` for an admitted `Candidate` row with an
//!   empty tool, input or output digest.
//!
//! ## Limits
//!
//! - Reads the `Candidate` rows only.

use std::path::Path;

use super::super::super::super::Diagnostic::Struct as Diagnostic;
use super::super::super::super::One::Fn as One;

/// Admitted candidates carry provenance.
pub fn Fn(Store:&Path) -> Result<Vec<Diagnostic>, String> {
	let mut Out:Vec<Diagnostic> = Vec::new();

	// An admitted candidate carries provenance: the tool and the input/output
	// digests that justify it. A proposal without them is not admissible.
	for Candidate in S!(crate::Knowledge::Candidate::Read(Store) |> Default) {
		if Candidate.Status == "Admitted"
			&& (Candidate.Tool.is_empty()
				|| Candidate.Input.is_empty()
				|| Candidate.Output.is_empty())
		{
			Out.push(One(
				"Candidate_Admitted_Has_Digests",
				&Candidate.ID,
				"Error",
				"admitted candidate has no tool/input/output provenance",
			));
		}
	}

	Ok(Out)
}
