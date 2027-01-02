//! # LibraryStore::Projection::View::Derive: fold the public families' projections into `View` rows: one per family declaring a `Projection`, with `ID` `Store/<Title>`, `Element` `Store` and shared

/// Fold the public families' projections into `View` rows: one view per
/// family that declares a `Projection` - `ID` `Store/<Title>`, `Element`
/// `Store`, `Reads` `[Family]`, `Output` `<Title>.md`, `Derivation`
/// `LibraryStore::Build::Model`, shared (`Anonymous: true`). Sorted by `ID`.
pub fn Fn(Store: &std::path::Path) -> Result<Vec<Type>, String> {
	let _ = Store;

	let mut Out: Vec<Type> = Vec::new();

	for Each in crate::Foundation::Family::Public::Fn() {
		if Each.Projection().is_none() {
			continue;
		}

		let Title = Each.Title();

		Out.push(Type {
			Anonymous: true,
			Derivation: String::from("Store::Model"),
			Element: String::from("Store"),
			ID: format!("Store/{Title}"),
			Key: String::new(),
			Output: format!("{Title}.md"),
			Reads: vec![Each.Name()],
		});
	}

	crate::Foundation::Family::Sort_By::Fn(&mut Out, |Each| Each.ID.clone());

	Ok(Out)
}

use super::*;
