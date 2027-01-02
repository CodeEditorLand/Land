//! # LibraryStore::Build::Model::Reductions: render the Reduction journal projection

/// Render the Reduction journal projection.
pub fn Fn(
	Element: &str,

	Revision: &str,

	Rows: &[crate::Flow::Reduction::Type],
) -> String {
	let Table: Vec<Vec<String>> = Rows
		.iter()
		.map(|Each| {
			vec![
				Each.Reducer.clone(),
				Each.Seq.to_string(),
				Each.Output_Digest.clone(),
				Each.Touches.join(", "),
			]
		})
		.collect();

	Projective::Render::Render::Fn(
		Element,
		"Reductions",
		Revision,
		&["Reducer", "Seq", "Output_Digest", "Touches"],
		&Table,
	)
}

use super::*;
