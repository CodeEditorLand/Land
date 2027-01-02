//! # LibraryStore::Build::Model::Requirement: render the Requirement projection for one owner

/// Render the Requirement projection for one owner.
pub fn Fn(
	Element: &str,

	Revision: &str,

	Rows: &[Projection_Requirement::Type],
) -> String {
	let Table: Vec<Vec<String>> = Rows
		.iter()
		.map(|Each| {
			vec![
				Each.ID.clone(),
				Each.Subject.clone(),
				Each.Predicate.clone(),
				Each.Status.clone(),
				Each.Gate.clone(),
			]
		})
		.collect();

	Projective::Render::Render::Fn(
		Element,
		"Requirement",
		Revision,
		&["ID", "Subject", "Predicate", "Status", "Gate"],
		&Table,
	)
}

use super::{Projection_Requirement, *};
