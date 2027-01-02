//! # LibraryStore::Build::Model::Changes: render the Change journal projection (one row per landed edit)

/// Render the Change journal projection (one row per landed edit).
pub fn Fn(
	Element: &str,

	Revision: &str,

	Rows: &[crate::Knowledge::Change::Type],
) -> String {
	let Table: Vec<Vec<String>> = Rows
		.iter()
		.map(|Each| {
			vec![
				Each.After.chars().take(12).collect::<String>(),
				Each.Path.clone(),
				Each.Predicate.clone(),
				Each.Verdict.clone(),
				Each.Gate.clone(),
			]
		})
		.collect();

	Projective::Render::Render::Fn(
		Element,
		"Changes",
		Revision,
		&["ID", "Subject", "Predicate", "Status", "Gate"],
		&Table,
	)
}

use super::*;
