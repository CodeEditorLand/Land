//! # LibraryStore::Build::Model::Terminals: render the Terminal projection

/// Render the Terminal projection.
pub fn Fn(
	Element: &str,

	Revision: &str,

	Rows: &[crate::Lifecycle::Terminal::Type],
) -> String {
	let Table: Vec<Vec<String>> = Rows
		.iter()
		.map(|Each| {
			vec![
				Each.ID.clone(),
				Each.Owner.clone(),
				Each.Kind.clone(),
				Each.Trigger.clone(),
				Each.Code.clone(),
				Each.Cleanup.join(" -> "),
			]
		})
		.collect();

	Projective::Render::Render::Fn(
		Element,
		"Terminals",
		Revision,
		&["ID", "Owner", "Kind", "Trigger", "Code", "Cleanup"],
		&Table,
	)
}

use super::*;
