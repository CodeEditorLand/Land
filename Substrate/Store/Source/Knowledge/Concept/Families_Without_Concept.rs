//! # LibraryStore::Knowledge::Concept::Families_Without_Concept

use super::*;

/// The families that have no `Concept` row naming them.
pub fn Fn(
	Store:&std::path::Path,
) -> Result<Vec<String>, String> {
	let Covered:Vec<String> =
		Read(Store)?.into_iter().map(|Each| Each.Family).collect();

	let mut Out:Vec<String> = Vec::new();

	for Each in crate::Foundation::Family::All::Fn() {
		if Each.Name == "Concept" {
			continue;
		}

		if !Covered.iter().any(|One| One == Each.Name) {
			Out.push(Each.Name.to_string());
		}
	}

	Out.sort();

	Ok(Out)
}
