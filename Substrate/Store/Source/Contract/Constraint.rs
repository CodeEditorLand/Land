//! # LibraryStore::Contract::Constraint: the constraints a composition must satisfy
//!
//! ## Contract
//!
//! - `Constraint` rows `{ ID, Host, Required, Forbidden }` MUST record the
//!   destination host and required/forbidden capability ids; `Defaults` holds
//!   the active desktop row; `From` maps a resolved build request to the row.
//! - A constraint without id or host, or a capability in both `Required` and
//!   `Forbidden`, MUST be refused at write; `From` MUST refuse a profile with
//!   no features, the `Electron` workbench, or any other unknown workbench by
//!   name.
//!
//! ## Limits
//!
//! - `Selection::Derive` solves against declared ground; changing requirements
//!   is a record change.
//! - Rows are declared through `Family!` (`Projection: "constraint"`).

Family! {

	Constraint,

	Schema: "Land.Knowledge.Constraint/dev",

	Table: Tabular::Storage::Table::Structure::Flow::Constraint::Const,

	Title: "Constraint",

	Projection: "constraint",

	Field {
		ID: String,

		Host: String,

		Required: Vec<String>,

		Forbidden: Vec<String>,
	},

	Key: |Each: &Type| Each.ID.clone(),

	Defaults: Defaults_Decl::Fn(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.ID.is_empty() || Each.Host.is_empty() {
			return Err(String::from(
				"a constraint record needs an id and a host",
			));
		}

		for ID in &Each.Required {
			if Each.Forbidden.iter().any(|Each| Each == ID) {
				return Err(format!(
					"constraint `{}` requires and forbids `{ID}`",

					Each.ID
				));
			}
		}

		Ok(())
	},

	Message: "every constraint record has an id and host; no id is both required and forbidden",
}

#[path = "Constraint/Defaults_Decl.rs"]
pub mod Defaults_Decl;

#[path = "Constraint/From.rs"]
pub mod From;

