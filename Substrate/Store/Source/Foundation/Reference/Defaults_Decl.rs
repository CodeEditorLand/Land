//! # LibraryStore::Foundation::Reference::Defaults_Decl: the external reference models the store's design borrows from

/// The external reference models the store's design borrows from.
pub(super) fn Fn() -> Vec<Type> {
	let Row = |ID: &str, Source: &str, Concepts: &[&str], Family: &str| {
		Type {
			Concepts: S!(Texted_List(Concepts)),

			Family: String::from(Family),

			ID: String::from(ID),

			Source: String::from(Source),
		}
	};

	vec![
		Row(
			"xstate",
			"xstate",
			&["statechart", "actor", "transition", "guard", "final state"],
			"StateFamily",
		),
		Row(
			"spacetime",
			"SpacetimeDB",
			&[
				"table",
				"reducer",
				"subscription",
				"deep-core style",
				"assertions",
			],
			"Reducer",
		),
		Row(
			"effect-ts",
			"effect-ts",
			&["Layer", "Schema", "Service"],
			"Feature",
		),
		Row("oxc", "oxc", &["AST", "Visit", "parser"], "Schema"),
		Row("foldkit", "foldkit", &["model", "update", "view"], "State"),
		Row(
			"tauri-docs",
			"tauri-docs",
			&["window", "command", "state"],
			"Route",
		),
		Row(
			"ratatui",
			"ratatui",
			&["terminal", "widget", "render"],
			"Terminal",
		),
	]
}

use super::*;
