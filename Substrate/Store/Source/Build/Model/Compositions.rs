//! # LibraryStore::Build::Model::Compositions: render the Composition projection

/// Render the Composition projection.
pub fn Fn(
	Element: &str,

	Revision: &str,

	Rows: &[crate::Contract::Composition::Type],
) -> String {
	let Table: Vec<Vec<String>> = Rows
		.iter()
		.map(|Each| vec![Each.ID.clone(), Each.Capabilities.join(", ")])
		.collect();

	Projective::Render::Render::Fn(
		Element,
		"Compositions",
		Revision,
		&["ID", "Capabilities"],
		&Table,
	)
}

use super::*;
