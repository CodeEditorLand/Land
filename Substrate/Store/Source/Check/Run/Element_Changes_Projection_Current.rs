//! # Store::Check::Run::Element_Changes_Projection_Current: every Element with a Model has its Changes projection
//!
//! ## Contract
//!
//! - `Fn(<Store>) -> Result<Vec<Diagnostic>, String>`: requires every Element
//!   with a `Model` directory to have `Model/Changes.md` headed `# <Name> -
//!   Changes`; reports `Element_Changes_Projection_Current` when the file is
//!   missing or not headed for the Element.
//!
//! ## Limits
//!
//! - Reads the `Element` directory under the Land root.

use std::path::Path;

use super::super::{Diagnostic, One};

/// Every Element with a Model has its Changes projection.
pub fn Fn(Store:&Path) -> Result<Vec<Diagnostic>, String> {
	let mut Out:Vec<Diagnostic> = Vec::new();

	// Every Element with a Model directory has a Model/Changes.md headed for
	// that Element (the per-Element slice of the Change journal).
	if let Some(Root) = S!(Parented(Store)) {
		let ElementDir = Root.join("Element");

		if let Ok(Entries) = std::fs::read_dir(&ElementDir) {
			for Entry in Entries.flatten() {
				let At = Entry.path();

				let Name = S!(Let_Some(S!(Name(At)), Name, {
					continue;
				}));

				if !At.join("Model").is_dir() {
					continue;
				}

				let File = At.join("Model").join("Changes.md");

				let Ok(Text) = std::fs::read_to_string(&File) else {
					Out.push(One(
						"Element_Changes_Projection_Current",
						&format!("Element/{Name}/Model/Changes.md"),
						"Error",
						"Element Changes projection is missing: run store \
						 project <Element>",
					));

					continue;
				};

				let Heading = format!("# {Name} - Changes");

				if !Text.contains(&Heading) {
					Out.push(One(
						"Element_Changes_Projection_Current",
						&format!("Element/{Name}/Model/Changes.md"),
						"Error",
						&format!(
							"Element Changes projection is not headed \
							 `{Heading}`"
						),
					));
				}
			}
		}
	}

	Ok(Out)
}
