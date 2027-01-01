//! # LibraryStore::Build::Check::Run::Model::Requirement: requirements carry every field and a known status
//!
//! ## Contract
//!
//! - `Fn(<Store>) -> Result<Vec<Diagnostic>, String>`: reports
//!   `Requirement_Consistent` for a row missing
//!   element/id/subject/predicate/gate/ status or naming a status outside
//!   Declared, Satisfied, Open, Refused, Waived.
//!
//! ## Limits
//!
//! - Reads the `Requirement` rows only.

/// Requirements carry every field and a known status.
pub fn Fn(Store:&Path) -> Result<Vec<Diagnostic>, String> {

	let mut Out:Vec<Diagnostic> = Vec::new();

	for Requirement in
		S!(crate::Projection::Requirement::Read(Store) |> Default)

	{
		if [
			&Requirement.Element,

			&Requirement.ID,

			&Requirement.Subject,

			&Requirement.Predicate,

			&Requirement.Gate,

			&Requirement.Status,
		]
		.iter()
		.any(|Each| Each.is_empty())

		{
			Out.push(One(
				"Requirement_Consistent",

				&Requirement.ID,

				"Error",

				"requirement is missing \
				 element/id/subject/predicate/gate/status",
			));
		}

		if !matches!(
			Requirement.Status.as_str(),

			"Declared" | "Satisfied" | "Open" | "Refused" | "Waived"
		) {
			Out.push(One(
				"Requirement_Consistent",

				&Requirement.ID,

				"Error",

				"requirement status is not one of Declared, Satisfied, Open, \
				 Refused, Waived",
			));
		}
	}

	Ok(Out)
}

use std::path::Path;

use super::super::super::super::{
	Diagnostic::CheckDiagnostic as Diagnostic,
	One::Fn as One,
};
