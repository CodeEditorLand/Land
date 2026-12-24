//! # LibraryStore::Build::Check::Run::Family::Family_Consistent: run every family's Consistent validation
//!
//! ## Contract
//!
//! - `Fn(<Store>) -> Result<Vec<Diagnostic>, String>`: runs each declared
//!   family's `Consistent` and reports each failing row under the family's
//!   derived `<Family>_Consistent` check id.
//!
//! ## Limits
//!
//! - One generic pass; the family owns its validation rule.

/// Run every family's Consistent validation.
pub fn Fn(Store:&Path) -> Result<Vec<Diagnostic>, String> {
	let mut Out:Vec<Diagnostic> = Vec::new();

	// One generic pass over the declared families: each family's `Consistent`
	// returns the rows that fail its validation, and the check id is the
	// family's derived `<Family>_Consistent`.
	for Family in crate::Foundation::Family::All::Fn() {
		for (Subject, Why) in S!((Family.Consistent)(Store) |> Default) {
			Out.push(One(Family.Check, &Subject, "Error", &Why));
		}
	}

	Ok(Out)
}

use std::path::Path;

use super::super::super::super::Diagnostic::Struct as Diagnostic;
use super::super::super::super::One::Fn as One;
