//! # LibraryStore::Build::Model::Machines: render the Machine transitions projection

/// Render the Machine transitions projection.
pub fn Fn(
	Element: &str,

	Revision: &str,

	Rows: &[crate::Lifecycle::Machine::Type],
) -> String {
	let Table: Vec<Vec<String>> = Rows
		.iter()
		.map(|Each| {
			vec![
				Each.Machine.clone(),
				Each.From.clone(),
				Each.Event.clone(),
				Each.To.clone(),
				Each.Guard.clone(),
			]
		})
		.collect();

	Projective::Render::Render::Fn(
		Element,
		"Machines",
		Revision,
		&["Machine", "From", "Event", "To", "Guard"],
		&Table,
	)
}

use super::*;
