//! # LibraryStore::Build::Check::Run::Family::Every_Family_Has_A_Reference: every family names a reference model or a none reason
//!
//! ## Contract
//!
//! - `Fn(<Store>) -> Result<Vec<Diagnostic>, String>`: reports
//!   `Every_Family_Has_A_Reference` for a declared family absent from the
//!   `Reference` table and from `Reference::None_Reference` with a non-empty
//!   reason.
//!
//! ## Limits
//!
//! - Reads the `Reference` rows and the declared families.

/// Every family names a reference model or a none reason.
pub fn Fn(Store:&Path) -> Result<Vec<Diagnostic>, String> {

	let mut Out:Vec<Diagnostic> = Vec::new();

	// Every family names a reference model or an explicit none with a reason.
	let Referenced = S!(crate::Foundation::Reference::Read(Store) |> Default);

	for Each in crate::Foundation::Family::All::Fn() {
		let Name = Each.Name();

		if Referenced.iter().any(|One| One.Family == Name) {
			continue;
		}

		match crate::Foundation::Reference::None_Reference::Const
			.iter()
			.find(|(Known, _)| *Known == Name.as_str())

		{
			Some((_, Why)) if !Why.is_empty() => {},

			Some(_) => {
				Out.push(One(
					"Every_Family_Has_A_Reference",

					&Name,

					"Error",

					"the none entry gives no reason",
				))
			},

			None => {
				Out.push(One(
					"Every_Family_Has_A_Reference",

					&Name,

					"Error",

					"family names no reference model and no none reason",
				))
			},
		}
	}

	Ok(Out)
}

use std::path::Path;

use super::super::super::super::{
	Diagnostic::CheckDiagnostic as Diagnostic,
	One::Fn as One,
};
