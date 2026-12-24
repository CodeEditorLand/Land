//! # LibraryStore::Build::Check::Run::Evidence::Every_Motif_Is_Claimed_Or_Decided: every mined motif is claimed or ignored
//!
//! ## Contract
//!
//! - `Fn(<Store>) -> Result<Vec<Diagnostic>, String>`: reports
//!   `Every_Motif_Is_Claimed_Or_Decided` for a `Mined` motif that is not
//!   claimed and has no `Ignore` decision naming it.
//!
//! ## Limits
//!
//! - Reads the `Mined` and `Decision` rows.

/// Every mined motif is claimed or ignored.
pub fn Fn(Store:&Path) -> Result<Vec<Diagnostic>, String> {
	let mut Out:Vec<Diagnostic> = Vec::new();

	// Every mined motif is claimed or explicitly ignored: the catalogue has no
	// silent unclaimed entry.
	let Ignored:bbtree::unsync::BBTreeSet<String> =
		S!(crate::Workflow::Decision::Read(Store) |> Default)
			.into_iter()
			.filter(|Each| Each.Kind == "Ignore")
			.map(|Each| Each.Subject)
			.collect();

	for Motif in S!(crate::Knowledge::Mined::Read(Store) |> Default) {
		if !Motif.Claimed && !Ignored.contains(&Motif.Motif) {
			Out.push(One(
				"Every_Motif_Is_Claimed_Or_Decided",
				&Motif.Motif,
				"Error",
				"mined motif is neither claimed nor ignored",
			));
		}
	}

	Ok(Out)
}

use std::path::Path;

use super::super::super::super::Diagnostic::Struct as Diagnostic;
use super::super::super::super::One::Fn as One;
