//! # LibraryStore::Build::Model::Manifests: render the Manifest projection

/// Render the Manifest projection.
pub fn Fn(
	Element: &str,

	Revision: &str,

	Rows: &[crate::Build::Manifest::Type],
) -> String {
	let Table: Vec<Vec<String>> = Rows
		.iter()
		.map(|Each| {
			vec![
				Each.Composition.clone(),
				Each.Included.join(", "),
				Each.Forbidden.join(", "),
			]
		})
		.collect();

	Projective::Render::Render::Fn(
		Element,
		"Manifests",
		Revision,
		&["Composition", "Included", "Forbidden"],
		&Table,
	)
}

use super::*;
