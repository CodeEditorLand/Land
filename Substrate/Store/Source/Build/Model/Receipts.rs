//! # LibraryStore::Build::Model::Receipts: render the Receipts projection for one owner

/// Render the Receipts projection for one owner.
pub fn Fn(Element: &str, Revision: &str, Rows: &[Receipt::Type]) -> String {
	let Table: Vec<Vec<String>> = Rows
		.iter()
		.map(|Each| {
			vec![
				Each.ID.clone(),
				Each.Rule.clone(),
				Each.Revision.clone(),
				Each.Output.clone(),
				Each.Gate.clone(),
				Each.Verdict.clone(),
			]
		})
		.collect();

	Projective::Render::Render::Fn(
		Element,
		"Receipts",
		Revision,
		&["ID", "Rule", "Revision", "Output", "Gate", "Verdict"],
		&Table,
	)
}

use super::*;
