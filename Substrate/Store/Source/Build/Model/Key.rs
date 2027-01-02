//! # LibraryStore::Build::Model::Key: render the Key projection

/// Render the Key projection.
pub fn Fn(
	Element: &str,

	Revision: &str,

	Rows: &[crate::Inventory::Key::Type],
) -> String {
	let Table: Vec<Vec<String>> = Rows
		.iter()
		.map(|Each| {
			vec![Each.Family.clone(), Each.ID.clone(), Each.Source.clone()]
		})
		.collect();

	Projective::Render::Render::Fn(
		Element,
		"Key",
		Revision,
		&["Family", "ID", "Source"],
		&Table,
	)
}

use super::*;
