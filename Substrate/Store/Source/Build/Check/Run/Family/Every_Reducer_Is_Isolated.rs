//! # LibraryStore::Build::Check::Run::Family::Every_Reducer_Is_Isolated: the reducer dispatch touches the store only
//!
//! ## Contract
//!
//! - `Fn(<Store>) -> Result<Vec<Diagnostic>, String>`: scans `Reducer.rs` and
//!   every file under `Reducer/` (the `Run` dispatcher and its leaves) for
//!   filesystem, network and process calls and reports each non-comment line as
//!   `Every_Reducer_Is_Isolated`.
//! - `MUST` skip lines whose trimmed start is `//`.
//!
//! ## Limits
//!
//! - Line scan, not a parse; a call spelled across two lines is not seen.

use std::path::Path;

use super::super::super::super::Diagnostic::Struct as Diagnostic;
use super::super::super::super::One::Fn as One;

/// The reducer dispatch touches the store only.
pub fn Fn(Store:&Path) -> Result<Vec<Diagnostic>, String> {
	let mut Out:Vec<Diagnostic> = Vec::new();

	// Reducer isolation: the dispatch body touches the store only.
	if let Ok(Isolation_Root) = Tabular::Storage::Address::Root::Fn(Store) {
		let Patterns = [
			"std::fs::",
			"std::net::",
			"std::process::",
			"Command::new",
			"TcpStream",
			"reqwest::",
			"ureq::",
		];

		let mut Files:Vec<std::path::PathBuf> =
			vec![Isolation_Root.join("Substrate/Store/Source/Flow/Reducer.rs")];

		Files.extend(::Hosted::Walk::FilesAny::Fn(
			&Isolation_Root.join("Substrate/Store/Source/Flow/Reducer"),
			&["rs"],
		));

		for File in Files {
			let Ok(Text) = std::fs::read_to_string(&File) else {
				continue;
			};

			let Relative = Spatial::Path::Relative_Or::Fn(&Isolation_Root, &File);

			for (Index, Line) in Text.lines().enumerate() {
				if Line.trim_start().starts_with("//") {
					continue;
				}

				if Patterns.iter().any(|Each| Line.contains(Each)) {
					Out.push(One(
						"Every_Reducer_Is_Isolated",
						&format!("{}:{}", Relative, Index + 1),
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
