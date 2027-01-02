//! # LibraryStore::Build::Model::Checks: render the Checks projection

/// Render the Checks projection.
pub fn Fn(
	Element: &str,

	Revision: &str,

	Rows: &[crate::Build::Check::Type],
) -> String {
	let Table: Vec<Vec<String>> = Rows
		.iter()
		.map(|Each| {
			vec![
				Each.ID.clone(),
				Each.Subject.clone(),
				Each.Severity.clone(),
				Each.Message.clone(),
			]
		})
		.collect();

	Projective::Render::Render::Fn(
		Element,
		"Checks",
		Revision,
		&["ID", "Subject", "Severity", "Message"],
		&Table,
	)
}

use super::*;
