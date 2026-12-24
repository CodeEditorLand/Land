//! # LibraryStore::Build::Check::Run::Model::Element_Changes_Projection_Current: every Element with a Model has its Changes projection
//!
//! ## Contract
//!
//! - `Fn(<Store>) -> Result<Vec<Diagnostic>, String>`: requires every Element
//!   with a `Model` directory, and the projector-owned `Substrate/Store`, to
//!   have `Model/Changes.md` headed `# <Name> - Changes`; reports
//!   `Element_Changes_Projection_Current` when the file is missing or not
//!   headed for the Element.
//!
//! ## Limits
//!
//! - Reads the `Element` directory and `Substrate/Store/Model` under the Land
//!   root.

use std::path::Path;

use super::super::super::super::Diagnostic::Struct as Diagnostic;
use super::super::super::super::One::Fn as One;

/// Every Element with a Model has its Changes projection.
pub fn Fn(Store:&Path) -> Result<Vec<Diagnostic>, String> {
	let mut Out:Vec<Diagnostic> = Vec::new();

	// Every Element with a Model directory has a Model/Changes.md headed for
	// that Element (the per-Element slice of the Change journal).
	if let Some(Root) = S!(Parented(Store)) {
		let ElementDir = Root.join("Element");

		for At in ::Hosted::Walk::Entries::Fn(&ElementDir) {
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
						"Element Changes projection is not headed `{Heading}`"
					),
				));
			}
		}

		// The Store crate is projector-owned beside the Elements: its Model
		// directory carries the same `Changes.md` projection, headed `Store`.
		let Store_Model = Root.join("Substrate").join("Store").join("Model");

		if Store_Model.is_dir() {
			let Store_File = Store_Model.join("Changes.md");

			let Store_Heading = "# Store - Changes";

			let Ok(Text) = std::fs::read_to_string(&Store_File) else {
				Out.push(One(
					"Element_Changes_Projection_Current",
					"Substrate/Store/Model/Changes.md",
					"Error",
					"Store Changes projection is missing: run store project \
					 Store",
				));

				return Ok(Out);
			};

			if !Text.contains(Store_Heading) {
				Out.push(One(
					"Element_Changes_Projection_Current",
					"Substrate/Store/Model/Changes.md",
					"Error",
					&format!(
						"Store Changes projection is not headed `{Store_Heading}`"
					),
				));
			}
		}
	}

	Ok(Out)
}
