//! # LibraryStore::Build::Check::Run::Model::Projection_Honours_Selection: projection receipts name their output digest
//!
//! ## Contract
//!
//! - `Fn(<Store>) -> Result<Vec<Diagnostic>, String>`: reports
//!   `Projection_Honours_Selection` for a `store:project` receipt whose id is
//!   not `project:<first 12 of output>` or whose output is not 64 characters.
//!
//! ## Limits
//!
//! - Only receipts with rule `store:project` are inspected.

use std::path::Path;

use super::super::super::super::Diagnostic::Struct as Diagnostic;
use super::super::super::super::One::Fn as One;

/// Projection receipts name their output digest.
pub fn Fn(Store:&Path) -> Result<Vec<Diagnostic>, String> {
	let mut Out:Vec<Diagnostic> = Vec::new();

	// Every projection receipt names the output digest it measured: the id is
	// `project:<first 12 of Output>`.
	for Each in S!(crate::Workflow::Receipt::Read(Store) |> Default) {
		if Each.Rule != "store:project" {
			continue;
		}

		let Expected = format!(
			"project:{}",
			Each.Output.chars().take(12).collect::<String>()
		);

		if Each.ID != Expected || Each.Output.len() != 64 {
			Out.push(One(
				"Projection_Honours_Selection",
				&Each.ID,
				"Error",
				"projection receipt id does not match its output digest",
			));
		}
	}

	Ok(Out)
}
