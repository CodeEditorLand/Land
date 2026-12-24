//! # LibraryStore::Build::Check::Run::Family::Every_Family_Has_A_Digest: every non-empty family records its table digest
//!
//! ## Contract
//!
//! - `Fn(<Store>) -> Result<Vec<Diagnostic>, String>`: for each non-empty
//!   family compares `Family::Table_Digest` with `Family::Stored_Digest` and
//!   reports a missing or stale digest as `Every_Family_Has_A_Digest`.
//!
//! ## Limits
//!
//! - Empty families are skipped.

/// Every non-empty family records its table digest.
pub fn Fn(Store:&Path) -> Result<Vec<Diagnostic>, String> {
	let mut Out:Vec<Diagnostic> = Vec::new();

	// Every non-empty family records its canonical digest in Metadata.
	for Family in crate::Foundation::Family::All::Fn() {
		let Rows = (Family.Count)(Store).unwrap_or(0);

		if Rows == 0 {
			continue;
		}

		let Actual =
			S!(crate::Foundation::Family::Table_Digest::Fn(Store, Family.Name) |> Default);

		let Key = Family.Projection.unwrap_or(Family.Name);

		match crate::Foundation::Family::Stored_Digest::Fn(Store, Key).unwrap_or(None) {
			Some(Stored) if Stored == Actual => {},

			Some(Stored) => {
				Out.push(One(
					"Every_Family_Has_A_Digest",
					Family.Name,
					"Error",
					&format!(
						"stored digest {Stored} differs from table digest \
						 {Actual}"
					),
				))
			},

			None => {
				Out.push(One(
					"Every_Family_Has_A_Digest",
					Family.Name,
					"Error",
					"family has rows but records no Metadata/<Family>/digest",
				))
			},
		}
	}

	Ok(Out)
}

use std::path::Path;

use super::super::super::super::Diagnostic::Struct as Diagnostic;
use super::super::super::super::One::Fn as One;
