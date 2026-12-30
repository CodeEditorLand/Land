//! # LibraryStore::Knowledge::Concept::Fold

/// Fold the family registry into the concept set: every family with no
/// concept gets one derived from its descriptor (`ID`/`Title`/`Family` = the
/// family name, `Source` = `land`, `Definition` = the family message,
/// `Status` = `Adopted`), sealed with `Digest_For`. Existing concepts win.
pub fn Fn(Store:&std::path::Path) -> Result<Vec<Type>, String> {

	let mut Out:Vec<Type> = Read(Store)?;

	let Covered:Vec<String> =
		Out.iter().map(|Each| Each.Family.clone()).collect();

	for Each in crate::Foundation::Family::All::Fn() {
		if Each.Name == "Concept" {
			continue;
		}

		if Covered.iter().any(|One| One == Each.Name) {
			continue;
		}

		let mut Row = Type {
			Definition:Each.Message.to_string(),

			Digest:String::new(),

			Family:Each.Name.to_string(),

			ID:Each.Name.to_string(),

			Source:String::from("land"),

			Status:String::from("Adopted"),

			Title:Each.Title.to_string(),
		};

		Row.Digest = Digest_For::Fn(&Row);

		Out.push(Row);
	}

	crate::Foundation::Family::Sort_By::Fn(&mut Out, |Each| Each.ID.clone());

	Ok(Out)
}

use super::*;
