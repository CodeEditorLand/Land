//! # LibraryStore::Build::Model::Touches: render the Touch journal projection

/// Render the Touch journal projection.
pub fn Fn(
	Element: &str,

	Revision: &str,

	Rows: &[crate::Flow::Rail::Touch],
) -> String {
	let Table: Vec<Vec<String>> = Rows
		.iter()
		.map(|Each| {
			vec![
				Each.Rail.clone(),
				Each.By.clone(),
				Each.Event.clone(),
				Each.State.clone(),
				Each.Seq.to_string(),
			]
		})
		.collect();

	Projective::Render::Render::Fn(
		Element,
		"Touches",
		Revision,
		&["Rail", "By", "Event", "State", "Seq"],
		&Table,
	)
}

use super::*;
