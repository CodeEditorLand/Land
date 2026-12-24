//! # LibraryStore::Build::Check::Run::Key::Require_Current: the Require table equals a fresh derivation
//!
//! ## Contract
//!
//! - `Fn(<Store>) -> Result<Vec<Diagnostic>, String>`: compares the stored
//!   `Require` rows with `Require::Derive` from the authored `Require/*.json`
//!   files and reports `Require_Current` on a difference.
//!
//! ## Limits
//!
//! - Runs only under the Land root (`Parented`); compares row lists.

/// The Require table equals a fresh derivation.
pub fn Fn(Store:&Path) -> Result<Vec<Diagnostic>, String> {
	let mut Out:Vec<Diagnostic> = Vec::new();

	// The authored files (`Require/*.json`) stay the input; the store records
	// what they said. Re-deriving here names a file edited after the record
	// was written instead of believing it.
	if let Some(Root) = S!(Parented(Store)) {
		let Wanted = S!(crate::Runtime::Require::Derive(Root) |> Default);

		let Stored = S!(crate::Runtime::Require::Read(Store) |> Default);

		if Stored != Wanted {
			Out.push(One(
				"Require_Current",
				"Require",
				"Error",
				&format!(
					"Require table has {} row(s), the files derive {}",
					Stored.len(),
					Wanted.len()
				),
			));
		}
	}

	Ok(Out)
}

use std::path::Path;

use super::super::super::Diagnostic::Struct as Diagnostic;
use super::super::super::One::Fn as One;
