//! # LibraryStore::Build::Check::Run::Key::Every_Read_Key_Is_Declared: every Land env key read by the source is declared
//!
//! ## Contract
//!
//! - `Fn(<Store>) -> Result<Vec<Diagnostic>, String>`: reports
//!   `Every_Read_Key_Is_Declared` for each key `Env::Undeclared` finds read in
//!   the source without a `.env.Land*` declaration.
//!
//! ## Limits
//!
//! - Runs only under the Land root (`Parented`).

/// Every Land env key read by the source is declared.
pub fn Fn(Store:&Path) -> Result<Vec<Diagnostic>, String> {
	let mut Out:Vec<Diagnostic> = Vec::new();

	// Every key the source reads in a Land-owned namespace (`Tier*`,
	// `Product*`, `Network*`) must be declared in a `.env.Land*` file.
	if let Some(Root) = S!(Parented(Store)) {
		for Key in crate::Runtime::Env::Undeclared::Fn(Store, Root) {
			Out.push(One(
				"Every_Read_Key_Is_Declared",
				&Key,
				"Error",
				&format!(
					"env key `{Key}` is read by the source but not declared \
					 in a .env.Land* file"
				),
			));
		}
	}

	Ok(Out)
}

use std::path::Path;

use super::super::super::Diagnostic::Struct as Diagnostic;
use super::super::super::One::Fn as One;
