//! # LibraryStore::Knowledge::Concept::Families_Without_Concept: the families that have no `Concept` row naming them

/// The families that have no `Concept` row naming them.
pub fn Fn(Store: &std::path::Path) -> Result<Vec<String>, String> {
	let Covered: Vec<String> =
		Read(Store)?.into_iter().map(|Each| Each.Family).collect();

	let mut Out: Vec<String> = Vec::new();

	for Each in crate::Foundation::Family::All::Fn() {
		let Name = Each.Name();

		if Name == "Concept" {
			continue;
		}

		if !Covered.iter().any(|One| One == &Name) {
			Out.push(Name);
		}
	}

	Out.sort();

	Ok(Out)
}

use super::*;
