//! # LibraryStore::Projection::View::Derive

/// Fold the public families' projections into `View` rows: one view per
/// family that declares a `Projection` - `ID` `Store/<Title>`, `Element`
/// `Store`, `Reads` `[Family]`, `Output` `<Title>.md`, `Derivation`
/// `LibraryStore::Build::Model`, shared (`Anonymous: true`). Sorted by `ID`.
pub fn Fn(Store:&std::path::Path) -> Result<Vec<Type>, String> {

	let _ = Store;

	let mut Out:Vec<Type> = Vec::new();

	for Each in crate::Foundation::Family::Public::Fn() {
		if Each.Projection.is_none() {
			continue;
		}

		Out.push(Type {
			Anonymous:true,
			Derivation:String::from("Store::Model"),
			Element:String::from("Store"),
			ID:format!("Store/{}", Each.Title),
			Key:String::new(),
			Output:format!("{}.md", Each.Title),
			Reads:vec![Each.Name.to_string()],
		});
	}

	crate::Foundation::Family::Sort_By::Fn(&mut Out, |Each| Each.ID.clone());

	Ok(Out)
}

use super::*;
