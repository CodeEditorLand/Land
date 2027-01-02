//! # LibraryStore::Build::Model::Channels: render the Channel projection

/// Render the Channel projection.
pub fn Fn(
	Element: &str,

	Revision: &str,

	Rows: &[crate::Contract::Channel::Type],
) -> String {
	let Table: Vec<Vec<String>> = Rows
		.iter()
		.map(|Each| {
			vec![
				Each.ID.clone(),
				Each.Service.clone(),
				Each.Side.clone(),
				format!("{}:{}", Each.Module, Each.Line.unwrap_or(0)),
			]
		})
		.collect();

	Projective::Render::Render::Fn(
		Element,
		"Channels",
		Revision,
		&["ID", "Service", "Side", "Module:Line"],
		&Table,
	)
}

use super::*;
