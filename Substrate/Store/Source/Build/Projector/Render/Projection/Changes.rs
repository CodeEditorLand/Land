//! # LibraryStore::Build::Projector::Render::Projection::Changes: the `Changes` projection recipe
//!
//! ## Contract
//!
//! - `Fn(<Store>, <Element>) -> Result<String, String>`: renders the `Changes`
//!   projection from the store rows.
//!
//! ## Limits
//!
//! - One recipe arm; the dispatcher is `Projector::Render::Fn`.

/// Renders the `Changes` projection from the store rows.
pub fn Fn(Store: &Path, Element: &str) -> Result<String, String> {
	let Rows = S!(crate::Knowledge::Change::Read(Store) |> Default);

	// A per-Element projection shows only that Element's rows: the
	// journal is one table, each Element's Model/Changes.md is the
	// slice of it whose subject lives under Element/<X>/.
	let Rows: Vec<crate::Knowledge::Change::Type> = if Element == "Land"
		|| Element == "Store"
	{
		Rows
	} else {
		let Prefix = format!("Element/{Element}/");

		Rows.into_iter().filter(|Each| Each.Path.starts_with(&Prefix)).collect()
	};

	Ok(Model::Changes::Fn(Element, "working-tree", &Rows))
}

use std::path::Path;

use crate::Build::Model;
