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

use std::path::Path;

use super::super::super::super::Diagnostic::Struct as Diagnostic;
use super::super::super::super::One::Fn as One;

/// Every family names a reference model or a none reason.
pub fn Fn(Store:&Path) -> Result<Vec<Diagnostic>, String> {
	let mut Out:Vec<Diagnostic> = Vec::new();

	// Every family names a reference model or an explicit none with a reason.
	let Referenced = S!(crate::Foundation::Reference::Read(Store) |> Default);

	for Each in crate::Foundation::Family::All::Fn() {
		if Referenced.iter().any(|One| One.Family == Each.Name) {
			continue;
		}

		match crate::Foundation::Reference::None_Reference::Const
			.iter()
			.find(|(Name, _)| *Name == Each.Name)
		{
			Some((_, Why)) if !Why.is_empty() => {},

			Some(_) => {
				Out.push(One(
					"Every_Family_Has_A_Reference",
					Each.Name,
					"Error",
					"the none entry gives no reason",
				))
			},

			None => {
				Out.push(One(
					"Every_Family_Has_A_Reference",
					Each.Name,
					"Error",
					"family names no reference model and no none reason",
				))
			},
		}
	}

	Ok(Out)
}
