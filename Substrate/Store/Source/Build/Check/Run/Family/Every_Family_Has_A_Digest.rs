//! # LibraryStore::Build::Check::Run::Family::Every_Family_Has_A_Digest: every non-empty family records its table digest
//!
//! ## Contract
//!
//! - `Fn(<Store>) -> Result<Vec<Diagnostic>, String>`: for each non-empty
//!   family compares the streamed `Family::Snapshot::Digest` with
//!   `Family::Snapshot::Stored_Digest` from the run's shared read snapshot (or
//!   the active reducer transaction) and reports a missing or stale digest as
//!   `Every_Family_Has_A_Digest`.
//!
//! ## Limits
//!
//! - Empty families are skipped.

/// Every non-empty family records its table digest.
pub fn Fn(Store:&Path) -> Result<Vec<Diagnostic>, String> {

	let mut Out:Vec<Diagnostic> = Vec::new();

	let Snapshot = crate::Foundation::Family::Snapshot::Fn(Store)?;

	// Every non-empty family records its canonical digest in Metadata.
	for Family in crate::Foundation::Family::All::Fn() {
		let Name = Family.Name();

		if Snapshot.Count(&Name).unwrap_or(0) == 0 {
			continue;
		}

		let Actual = Snapshot.Digest(&Name).unwrap_or_default();

		let Key = Family.Projection().unwrap_or_else(|| Name.clone());

		match Snapshot.Stored_Digest(&Key).unwrap_or(None) {
			Some(Stored) if Stored == Actual => {},

			Some(Stored) => {
				Out.push(One(
					"Every_Family_Has_A_Digest",

					&Name,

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

					&Name,

					"Error",

					"family has rows but records no Metadata/<Family>/digest",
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
