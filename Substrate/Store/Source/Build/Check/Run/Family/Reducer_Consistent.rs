//! # LibraryStore::Build::Check::Run::Family::Reducer_Consistent: the Reducer table equals Reducer::Defaults
//!
//! ## Contract
//!
//! - `Fn(<Store>) -> Result<Vec<Diagnostic>, String>`: reports
//!   `Reducer_Consistent` for a declared reducer absent from the table and for
//!   a stored reducer no longer declared.
//!
//! ## Limits
//!
//! - Reads the `Reducer` rows and `Reducer::Defaults`.

/// The Reducer table equals Reducer::Defaults.
pub fn Fn(Store:&Path) -> Result<Vec<Diagnostic>, String> {

	let mut Out:Vec<Diagnostic> = Vec::new();

	let Reducers = S!(crate::Flow::Reducer::Read(Store) |> Default);

	let Stored_Reducers:bbtree::unsync::BBTreeSet<String> =
		Reducers.iter().map(|Each| Each.ID.clone()).collect();

	let Declared_Reducers:bbtree::unsync::BBTreeSet<String> =
		crate::Flow::Reducer::Defaults()
			.into_iter()
			.map(|Each| Each.ID)
			.collect();

	for Missing in Declared_Reducers.difference(&Stored_Reducers) {
		Out.push(One(
			"Reducer_Consistent",

			Missing,

			"Error",

			"declared reducer is not in the Reducer table",
		));
	}

	for Stale in Stored_Reducers.difference(&Declared_Reducers) {
		Out.push(One(
			"Reducer_Consistent",

			Stale,

			"Error",

			"reducer is in the table but no longer declared",
		));
	}

	Ok(Out)
}

use std::path::Path;

use super::super::super::super::{
	Diagnostic::CheckDiagnostic as Diagnostic,
	One::Fn as One,
};
