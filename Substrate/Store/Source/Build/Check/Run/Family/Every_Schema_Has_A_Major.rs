//! # LibraryStore::Build::Check::Run::Family::Every_Schema_Has_A_Major: every family schema names a major suffix
//!
//! ## Contract
//!
//! - `Fn(<Store>) -> Result<Vec<Diagnostic>, String>`: reports
//!   `Every_Schema_Has_A_Major` for a declared family whose `SCHEMA` has no
//!   non-empty suffix after `/`.
//!
//! ## Limits
//!
//! - Reads the family declarations only.

/// Every family schema names a major suffix.
pub fn Fn(Store:&Path) -> Result<Vec<Diagnostic>, String> {

	let mut Out:Vec<Diagnostic> = Vec::new();

	// Every family's record schema names a major (`/dev` or `/N`).
	for Family in crate::Foundation::Family::All::Fn() {
		let Schema = Family.Schema();

		let Major =
			S!(Or_Map(Schema.rsplit_once('/'), |(_, Each)| Each, ""));

		if Major.is_empty() {
			Out.push(One(
				"Every_Schema_Has_A_Major",

				&Family.Name(),

				"Error",

				"family schema id has no major suffix after `/`",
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
