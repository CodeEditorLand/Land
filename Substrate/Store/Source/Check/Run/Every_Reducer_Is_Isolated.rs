//! # Store::Check::Run::Every_Reducer_Is_Isolated: the reducer dispatch touches the store only
//!
//! ## Contract
//!
//! - `Fn(<Store>) -> Result<Vec<Diagnostic>, String>`: scans
//!   `Substrate/Store/Source/Reducer.rs` for filesystem, network and process
//!   calls and reports each non-comment line as `Every_Reducer_Is_Isolated`.
//! - `MUST` skip lines whose trimmed start is `//`.
//!
//! ## Limits
//!
//! - Line scan, not a parse; a call spelled across two lines is not seen.

use std::path::Path;

use super::super::{Diagnostic, One};

/// The reducer dispatch touches the store only.
pub fn Fn(Store:&Path) -> Result<Vec<Diagnostic>, String> {
	let mut Out:Vec<Diagnostic> = Vec::new();

	// Reducer isolation: the dispatch body touches the store only.
	if let Ok(Isolation_Root) = Tabular::Address::Root(Store) {
		if let Ok(Text) = std::fs::read_to_string(
			Isolation_Root.join("Substrate/Store/Source/Reducer.rs"),
		) {
			let Patterns = [
				"std::fs::",
				"std::net::",
				"std::process::",
				"Command::new",
				"TcpStream",
				"reqwest::",
				"ureq::",
			];

			for (Index, Line) in Text.lines().enumerate() {
				if Line.trim_start().starts_with("//") {
					continue;
				}

				if Patterns.iter().any(|Each| Line.contains(Each)) {
					Out.push(One(
						"Every_Reducer_Is_Isolated",
						&format!(
							"Substrate/Store/Source/Reducer.rs:{}",
							Index + 1
						),
						"Error",
						"reducer dispatch touches I/O; reducers only read and \
						 write the store",
					));
				}
			}
		}
	}

	Ok(Out)
}
