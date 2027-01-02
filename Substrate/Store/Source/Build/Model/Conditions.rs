//! # LibraryStore::Build::Model::Conditions: render the host-condition sites (Kind, Expression, Module:Line)

/// Render the host-condition sites (Kind, Expression, Module:Line).
pub fn Fn(
	Element: &str,

	Revision: &str,

	Rows: &[crate::Contract::Condition::Type],
) -> String {
	let Table: Vec<Vec<String>> = Rows
		.iter()
		.map(|Each| {
			vec![
				Each.Kind.clone(),
				Each.Expression.clone(),
				format!("{}:{}", Each.Module, Each.Line.unwrap_or(0)),
			]
		})
		.collect();

	Projective::Render::Render::Fn(
		Element,
		"Conditions",
		Revision,
		&["Kind", "Expression", "Module:Line"],
		&Table,
	)
}

use super::*;
