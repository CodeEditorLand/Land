//! # LibraryStore::Build::Model::Routes: render the Route projection: command id, handler, owner, capability, state

/// Render the Route projection: command id, handler, owner, capability, state.
pub fn Fn(
	Element: &str,

	Revision: &str,

	Rows: &[crate::Contract::Route::Type],
) -> String {
	let Table: Vec<Vec<String>> = Rows
		.iter()
		.map(|Each| {
			vec![
				Each.Command.clone(),
				Each.Handler.clone(),
				Each.Owner.clone(),
				Each.Capability.clone(),
				Each.State.clone(),
			]
		})
		.collect();

	Projective::Render::Render::Fn(
		Element,
		"Routes",
		Revision,
		&["Command", "Handler", "Owner", "Capability", "State"],
		&Table,
	)
}

use super::*;
