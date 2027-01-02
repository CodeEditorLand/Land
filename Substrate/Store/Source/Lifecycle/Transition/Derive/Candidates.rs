//! # LibraryStore::Lifecycle::Transition::Derive::Candidates: derive the candidate transitions of one state family

/// Derive the candidate transitions of one state family.
pub fn Fn(Store: &Path, Family: &str) -> Result<Vec<Row>, String> {
	let Families = crate::Lifecycle::StateFamily::Read(Store)?;

	let Families: Vec<&crate::Lifecycle::StateFamily::Type> =
		Families.iter().filter(|Each| Each.Name == Family).collect();

	if Families.is_empty() {
		return Err(format!("transitions: state family `{Family}` is absent"));
	}

	let Events = S!(crate::Lifecycle::Event::Read(Store) |> Default);

	let mut Out = Vec::new();

	for One in Families {
		for Event in Events.iter().filter(|Each| Each.Module == One.Module) {
			for From in &One.Members {
				Out.push(Row {
					Event: Event.Name.clone(),

					From: From.clone(),

					Guard: Event.Name.clone(),

					To: String::from("Any"),
				});
			}
		}
	}

	Ok(Out)
}

use super::*;
