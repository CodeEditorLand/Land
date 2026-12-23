//! # LibraryStore::Check::Run::Every_Export_Has_A_Dialect: every export names a declared dialect operation
//!
//! ## Contract
//!
//! - `Fn(<Store>) -> Result<Vec<Diagnostic>, String>`: reports
//!   `Every_Export_Has_A_Dialect` for an `Export` row whose `Dialect` is absent
//!   from the `Dialect` table, or whose `Operation` is not in that dialect's
//!   `Operations`.
//!
//! ## Limits
//!
//! - Reads the `Export` and `Dialect` rows; conformance beyond the operation
//!   list belongs to Exchange.

use std::path::Path;

use super::super::{Diagnostic, One};

/// Every export names a dialect that exists and an operation it declares.
pub fn Fn(Store:&Path) -> Result<Vec<Diagnostic>, String> {

	let mut Out:Vec<Diagnostic> = Vec::new();

	// Every export names a dialect row and an operation that dialect declares.
	let Dialects = S!(crate::Dialect::Read(Store) |> Default);

	for Each in S!(crate::Export::Read(Store) |> Default) {
		match Dialects.iter().find(|One| One.Name == Each.Dialect) {
			None => {
				Out.push(One(
					"Every_Export_Has_A_Dialect",

					&Each.ID,

					"Error",

					&format!(
						"export names a dialect absent from the Dialect table: {}",
						Each.Dialect
					),
				))
			},

			Some(Dialect) => {
				if !Dialect.Operations.contains(&Each.Operation) {
					Out.push(One(
						"Every_Export_Has_A_Dialect",

						&Each.ID,

						"Error",

						&format!(
							"export names an operation absent from dialect {}: {}",
							Each.Dialect, Each.Operation
						),
					))
				}
			},
		}
	}

	Ok(Out)
}
