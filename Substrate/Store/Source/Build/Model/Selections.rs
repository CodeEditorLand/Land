//! # LibraryStore::Build::Model::Selections

/// Render the Selection projection.
pub fn Fn(
	Element:&str,

	Revision:&str,

	Rows:&[crate::Contract::Selection::Type],
) -> String {

	let Table:Vec<Vec<String>> = Rows
		.iter()
		.map(|Each| {
			vec![Each.ID.clone(), Each.Composition.clone(), Each.Host.clone()]
		})
		.collect();

	Projective::Render::Render::Fn(
		Element,

		"Selections",

		Revision,

		&["ID", "Composition", "Host"],

		&Table,
	)
}

use super::*;
