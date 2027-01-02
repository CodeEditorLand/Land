//! # LibraryStore::Build::Model::Rails: render the Rail projection

/// Render the Rail projection.
pub fn Fn(
	Element: &str,

	Revision: &str,

	Rows: &[crate::Flow::Rail::Type],
) -> String {
	let Table: Vec<Vec<String>> = Rows
		.iter()
		.map(|Each| {
			vec![
				Each.ID.clone(),
				Each.State.clone(),
				Each.Seq.to_string(),
				Each.Digest.clone(),
			]
		})
		.collect();

	Projective::Render::Render::Fn(
		Element,
		"Rails",
		Revision,
		&["ID", "State", "Seq", "Digest"],
		&Table,
	)
}

use super::*;
