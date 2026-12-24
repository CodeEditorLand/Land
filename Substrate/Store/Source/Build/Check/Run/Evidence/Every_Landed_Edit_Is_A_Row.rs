//! # LibraryStore::Build::Check::Run::Evidence::Every_Landed_Edit_Is_A_Row: every change row carries a path, digest and date
//!
//! ## Contract
//!
//! - `Fn(<Store>) -> Result<Vec<Diagnostic>, String>`: reports
//!   `Every_Landed_Edit_Is_A_Row` for a `Change` row with an empty path or date
//!   or an after digest that is not 64 hex characters.
//!
//! ## Limits
//!
//! - Reads the `Change` rows only.

use std::path::Path;

use super::super::super::super::Diagnostic::Struct as Diagnostic;
use super::super::super::super::One::Fn as One;

/// Every change row carries a path, digest and date.
pub fn Fn(Store:&Path) -> Result<Vec<Diagnostic>, String> {
	let mut Out:Vec<Diagnostic> = Vec::new();

	// Every landed edit names a path, a 64-hex after digest and a date.
	for Each in S!(crate::Knowledge::Change::Read(Store) |> Default) {
		let Hex = Each.After.len() == 64
			&& Each.After.chars().all(|Each| Each.is_ascii_hexdigit());

		if Each.Path.is_empty() || !Hex || Each.At.is_empty() {
			Out.push(One(
				"Every_Landed_Edit_Is_A_Row",
				&format!("{}@{}", Each.Path, Each.After),
				"Error",
				"change row needs a path, a 64-hex after digest and a date",
			));
		}
	}

	Ok(Out)
}
