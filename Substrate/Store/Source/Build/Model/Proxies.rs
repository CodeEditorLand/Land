//! # LibraryStore::Build::Model::Proxies: render the Proxy projection

/// Render the Proxy projection.
pub fn Fn(
	Element: &str,

	Revision: &str,

	Rows: &[crate::Contract::Proxy::Type],
) -> String {
	let Table: Vec<Vec<String>> = Rows
		.iter()
		.map(|Each| {
			vec![
				Each.ID.clone(),
				Each.Interface.clone(),
				Each.Side.clone(),
				format!("{}:{}", Each.Module, Each.Line.unwrap_or(0)),
			]
		})
		.collect();

	Projective::Render::Render::Fn(
		Element,
		"Proxies",
		Revision,
		&["ID", "Interface", "Side", "Module:Line"],
		&Table,
	)
}

use super::*;
