//! # LibraryStore::Build::Model::Capabilities: render the Capability projection

/// Render the Capability projection.
pub fn Fn(
	Element: &str,

	Revision: &str,

	Rows: &[crate::Contract::Capability::Type],
) -> String {
	let Table: Vec<Vec<String>> = Rows
		.iter()
		.map(|Each| {
			vec![
				Each.ID.clone(),
				Each.Provided_By.clone(),
				Each.Compiled.to_string(),
				Each.Feature.clone(),
				Each.Tokens.join(", "),
			]
		})
		.collect();

	Projective::Render::Render::Fn(
		Element,
		"Capabilities",
		Revision,
		&["ID", "Provided_By", "Compiled", "Feature", "Tokens"],
		&Table,
	)
}

use super::*;
