//! # LibraryStore::Build::Model::Services: render the Service projection

/// Render the Service projection.
pub fn Fn(
	Element: &str,

	Revision: &str,

	Rows: &[crate::Contract::Service::Type],
) -> String {
	let Table: Vec<Vec<String>> = Rows
		.iter()
		.map(|Each| {
			vec![
				Each.ID.clone(),
				Each.Symbol.clone(),
				Each.Side.clone(),
				format!("{}:{}", Each.Module, Each.Line.unwrap_or(0)),
				Each.Dependents.to_string(),
			]
		})
		.collect();

	Projective::Render::Render::Fn(
		Element,
		"Services",
		Revision,
		&["ID", "Symbol", "Side", "Module:Line", "Dependents"],
		&Table,
	)
}

use super::*;
