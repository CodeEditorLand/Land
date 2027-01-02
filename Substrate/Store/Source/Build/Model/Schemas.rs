//! # LibraryStore::Build::Model::Schemas: render the VSCode declarations table (ID, Kind, Side, Module:Line)

/// Render the VSCode declarations table (ID, Kind, Side, Module:Line).
pub fn Fn(
	Element: &str,

	Revision: &str,

	Rows: &[crate::Contract::Schema::Type],
) -> String {
	let Table: Vec<Vec<String>> = Rows
		.iter()
		.map(|Each| {
			vec![
				Each.ID.clone(),
				Each.Kind.clone(),
				Each.Side.clone(),
				format!("{}:{}", Each.Module, Each.Line.unwrap_or(0)),
			]
		})
		.collect();

	Projective::Render::Render::Fn(
		Element,
		"Schemas",
		Revision,
		&["ID", "Kind", "Side", "Module:Line"],
		&Table,
	)
}

use super::*;
