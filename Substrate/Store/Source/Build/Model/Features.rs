//! # LibraryStore::Build::Model::Features: render the Features projection

/// Render the Features projection.
pub fn Fn(
	Element: &str,

	Revision: &str,

	Rows: &[crate::Contract::Feature::Type],
) -> String {
	let Table: Vec<Vec<String>> = Rows
		.iter()
		.map(|Each| {
			vec![
				Each.ID.clone(),
				Each.Element.clone(),
				Each.Capability.clone(),
				Each.Reducer.clone(),
				Each.Macro.clone(),
				if Each.Type.is_empty() {
					String::from("hole")
				} else {
					Each.Type.clone()
				},
				Each.Rails.join(","),
			]
		})
		.collect();

	Projective::Render::Render::Fn(
		Element,
		"Features",
		Revision,
		&["ID", "Element", "Capability", "Reducer", "Macro", "Type", "Rails"],
		&Table,
	)
}

use super::*;
