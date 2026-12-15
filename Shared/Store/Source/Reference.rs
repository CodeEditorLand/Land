//! # Store::Reference: external reference models, catalogued as rows
//!
//! ## What this is
//!
//! `Reference` rows: `{ Id, Source, Path, Concepts, Family }` - one row per
//! external model the store's design borrows from (xstate statecharts,
//! SpacetimeDB tables/reducers/deep-core style, effect-ts Layer/Schema,
//! oxc AST, foldkit model/update/view, ratatui), naming the family it informs.
//!
//! Declared through `Family!` (`Projection: "references"`); the research lives
//! under `~/Developer/Documentation/Module/`.
//!
//! ## What it refuses
//!
//! - A reference without an id, a source or a family.

crate::Family! {
	Reference,
	Schema: "Land.Knowledge.Reference/dev",
	Table: Reference,
	Title: "References",
	Projection: "references",
	Fields {
		Id: String,
		Source: String,
		Path: String,
		Concepts: Vec<String>,
		Family: String,
	},
	Key: |Each: &Type| Each.Id.clone(),
	Defaults: Defaults_Decl(),
	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.Id.is_empty() || Each.Source.is_empty() || Each.Family.is_empty() {
			return Err(String::from(
				"a reference needs an id, a source and a family",
			));
		}

		Ok(())
	},
	Message: "every reference names an id, a source, its concepts and the family it informs",
}

/// The external reference models the store's design borrows from.
fn Defaults_Decl() -> Vec<Type> {
	let Row = |Id:&str, Source:&str, Path:&str, Concepts:&[&str], Family:&str| Type {
		Id:String::from(Id),

		Source:String::from(Source),

		Path:String::from(Path),

		Concepts:Concepts.iter().map(|Each| Each.to_string()).collect(),

		Family:String::from(Family),
	};

	vec![
		Row(
			"xstate",
			"xstate",
			"~/Developer/Documentation/Module/xstate/docs/cheatsheet.md",
			&["statechart", "actor", "transition", "guard", "final state"],
			"StateFamily",
		),
		Row(
			"spacetime",
			"SpacetimeDB",
			"~/Developer/Documentation/Module/SpacetimeDB/docs/DEEP_DATABASE_STYLE.md",
			&["table", "reducer", "subscription", "deep-core style", "assertions"],
			"Reducer",
		),
		Row(
			"effect-ts",
			"effect-ts",
			"~/Developer/Documentation/Module/effect-ts",
			&["Layer", "Schema", "Service"],
			"Feature",
		),
		Row(
			"oxc",
			"oxc",
			"~/Developer/Documentation/Module/oxc",
			&["AST", "Visit", "parser"],
			"Schema",
		),
		Row(
			"foldkit",
			"foldkit",
			"~/Developer/Documentation/Module/foldkit",
			&["model", "update", "view"],
			"State",
		),
		Row(
			"tauri-docs",
			"tauri-docs",
			"~/Developer/Documentation/Module/tauri-docs",
			&["window", "command", "state"],
			"Route",
		),
		Row(
			"ratatui",
			"ratatui",
			"~/Developer/Documentation/Module/ratatui",
			&["terminal", "widget", "render"],
			"Terminal",
		),
	]
}
