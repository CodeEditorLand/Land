//! # LibraryStore::Build::Check::Run::Evidence::Every_Tool_Names_Tables: tools read and write only known tables
//!
//! ## Contract
//!
//! - `Fn(<Store>) -> Result<Vec<Diagnostic>, String>`: reports
//!   `Every_Tool_Names_Tables` for a `Tool` row naming a table outside the
//!   declared families and the fixed extra table list.
//!
//! ## Limits
//!
//! - Reads the `Tool` rows and the family declarations.

/// Tools read and write only known tables.
pub fn Fn(Store:&Path) -> Result<Vec<Diagnostic>, String> {

	let mut Out:Vec<Diagnostic> = Vec::new();

	// A tool is a replayable helper: the tables it names must exist.
	let Known_Tables:bbtree::unsync::BBTreeSet<String> =
		crate::Foundation::Family::All::Fn()
			.iter()
			.map(|Each| Each.Name.to_string())
			.chain(
				[
					"Rail",

					"Touch",

					"Reduction",

					"Selection",

					"Diagnostic",

					"Source",

					"Model",

					"Metadata",
				]
				.iter()
				.map(|Each| Each.to_string()),
			)
			.collect();

	for Tool in S!(crate::Knowledge::Tool::Read(Store) |> Default) {
		for Name in Tool.Reads.iter().chain(Tool.Writes.iter()) {
			if !Known_Tables.contains(Name) {
				Out.push(One(
					"Every_Tool_Names_Tables",

					&Tool.ID,

					"Error",

					&format!("tool names unknown table `{Name}`"),
				));
			}
		}
	}

	Ok(Out)
}

use std::path::Path;

use super::super::super::super::{
	Diagnostic::Struct as Diagnostic,
	One::Fn as One,
};
