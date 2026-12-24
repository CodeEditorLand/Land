//! # LibraryStore::Build::Check::Run::Key::Every_Env_Key_Is_Read: every declared env key has a reader
//!
//! ## Contract
//!
//! - `Fn(<Store>) -> Result<Vec<Diagnostic>, String>`: reports
//!   `Every_Env_Key_Is_Read` for an `Env` row whose verdict is `Orphan`.
//!
//! ## Limits
//!
//! - Reads the `Env` rows only.

/// Every declared env key has a reader.
pub fn Fn(Store:&Path) -> Result<Vec<Diagnostic>, String> {
	let mut Out:Vec<Diagnostic> = Vec::new();

	// A declared env key with no reader is a knob with no owner: the `Env`
	// derivation records the first reader it found, and an empty reader is
	// the Orphan verdict.
	for Each in S!(crate::Runtime::Env::Read(Store) |> Default) {
		if Each.Verdict == "Orphan" {
			Out.push(One(
				"Every_Env_Key_Is_Read",
				&Each.Key,
				"Error",
				&format!(
					"env key `{}` is declared in {} but no source reads it",
					Each.Key,
					Each.Profiles.join(", ")
				),
			));
		}
	}

	Ok(Out)
}

use std::path::Path;

use super::super::super::Diagnostic::Struct as Diagnostic;
use super::super::super::One::Fn as One;
