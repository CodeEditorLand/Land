//! # LibraryStore::Build::Model::Reducers: render the Reducers projection

/// Render the Reducers projection.
pub fn Fn(
	Element: &str,

	Revision: &str,

	Rows: &[crate::Flow::Reducer::Type],
) -> String {
	let Table: Vec<Vec<String>> = Rows
		.iter()
		.map(|Each| {
			vec![
				Each.ID.clone(),
				Each.Element.clone(),
				Each.Kind.clone(),
				Each.Reads.join(","),
				Each.Writes.join(","),
			]
		})
		.collect();

	Projective::Render::Render::Fn(
		Element,
		"Reducers",
		Revision,
		&["ID", "Element", "Kind", "Reads", "Writes"],
		&Table,
	)
}

use super::*;
