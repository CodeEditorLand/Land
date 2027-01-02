//! # LibraryStore::Projection::Listener::Derive: fold `View` rows into listeners: one listener per view (`ID` `View/<view.ID>`, `Table` its first read, `Where` empty, `View` its output)

/// Fold `View` rows into listeners: one listener per view (`ID`
/// `View/<view.ID>`, `Table` its first read, `Where` empty, `View` its
/// output). Existing listeners win; sorted by `ID`.
pub fn Fn(Store: &std::path::Path) -> Result<Vec<Type>, String> {
	let mut Out: Vec<Type> = Read(Store)?;

	for Each in crate::Projection::View::Read(Store)? {
		let Table = S!(Let_Some(Each.Reads.first(), Table, {
			continue;
		}));

		let ID = format!("View/{}", Each.ID);

		if Out.iter().any(|One| One.ID == ID) {
			continue;
		}

		Out.push(Type {
			ID,
			Table: Table.clone(),
			View: Each.Output.clone(),
			Where: String::new(),
		});
	}

	crate::Foundation::Family::Sort_By::Fn(&mut Out, |Each| Each.ID.clone());

	Ok(Out)
}

use super::*;
