//! # LibraryStore::Build::Check::Run::Model::Position: the stored Position rows equal Position::Derive
//!
//! ## Contract
//!
//! - `Fn(<Store>) -> Result<Vec<Diagnostic>, String>`: compares the stored
//!   `Position` rows with `Position::Derive` and reports a stale or missing row
//!   as `Position_Consistent`, subject the family name.
//!
//! ## Limits
//!
//! - Compares the four booleans (Discovered, Modelled, Generated, Implemented).

use std::path::Path;

use super::super::super::super::Diagnostic::Struct as Diagnostic;
use super::super::super::super::One::Fn as One;

/// The stored Position rows equal Position::Derive.
pub fn Fn(Store:&Path) -> Result<Vec<Diagnostic>, String> {
	let mut Out:Vec<Diagnostic> = Vec::new();

	// The stored Position table equals what Derive computes from the tables.
	{
		let Derived_Position = S!(crate::Lifecycle::Position::Derive::Fn(Store) |> Default);

		let Stored_Position = S!(crate::Lifecycle::Position::Read(Store) |> Default);

		for Want in &Derived_Position {
			match Stored_Position.iter().find(|Each| Each.Family == Want.Family)
			{
				Some(Was)
					if Was.Discovered == Want.Discovered
						&& Was.Modelled == Want.Modelled
						&& Was.Generated == Want.Generated
						&& Was.Implemented == Want.Implemented => {},

				Some(_) => {
					Out.push(One(
						"Position_Consistent",
						&Want.Family,
						"Error",
						"position row is stale: run Position::Write with \
						 Position::Derive",
					))
				},

				None => {
					Out.push(One(
						"Position_Consistent",
						&Want.Family,
						"Error",
						"position row is missing",
					))
				},
			}
		}
	}

	Ok(Out)
}
