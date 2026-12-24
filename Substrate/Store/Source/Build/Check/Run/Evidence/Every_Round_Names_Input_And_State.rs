//! # LibraryStore::Build::Check::Run::Evidence::Every_Round_Names_Input_And_State: every round names its input digest and state hash
//!
//! ## Contract
//!
//! - `Fn(<Store>) -> Result<Vec<Diagnostic>, String>`: reports
//!   `Every_Round_Names_Input_And_State` for a `Round` row with an empty input
//!   digest or state hash.
//!
//! ## Limits
//!
//! - Reads the `Round` rows only.

/// Every round names its input digest and state hash.
pub fn Fn(Store:&Path) -> Result<Vec<Diagnostic>, String> {
	let mut Out:Vec<Diagnostic> = Vec::new();

	// Every recorded round names its input digest and state hash.
	for Round in S!(crate::Flow::Round::Read(Store) |> Default) {
		if Round.Input.is_empty() || Round.State.is_empty() {
			Out.push(One(
				"Every_Round_Names_Input_And_State",
				&Round.Round.to_string(),
				"Error",
				"round is missing its input digest or state hash",
			));
		}
	}

	Ok(Out)
}

use std::path::Path;

use super::super::super::super::Diagnostic::Struct as Diagnostic;
use super::super::super::super::One::Fn as One;
