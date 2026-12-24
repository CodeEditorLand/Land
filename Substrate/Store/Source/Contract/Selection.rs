//! # LibraryStore::Contract::Selection: the active composition and host
//!
//! ## Contract
//!
//! - `Selection` rows `{ ID: "Active", Composition, Host }` MUST record the
//!   authored composition/host choice; switching is a record change, not an
//!   environment override.
//! - `Active` MUST read the one active row; a selection without a composition
//!   MUST be refused at write; a missing selection MUST be an explicit error
//!   naming the absent row.
//! - `Derive` MUST return the one composition satisfying the constraint (host,
//!   required/forbidden capabilities); empty host, unsatisfied constraints or
//!   ambiguous matches MUST be refused naming the reason and ids.
//!
//! ## Limits
//!
//! - Rows are declared through `Family!` (`Projection: "selections"`); the
//!   selection drives rails, cfg flags, routes and manifest.
//! - Derivation is entailed by composition and capability rows; never a pick by
//!   order.

Family! {

	Selection,

	Schema: "Land.Knowledge.Selection/dev",

	Table: Tabular::Storage::Table::Structure::Flow::Selection::Const,

	Title: "Selections",

	Projection: "selections",

	Field {
		ID: String,

		Composition: String,

		Host: String,
	},

	Key: |Each: &Type| Each.ID.clone(),

	Defaults: Defaults_Decl::Fn(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.ID.is_empty() || Each.Composition.is_empty() {
			return Err(String::from(
				"a selection needs an id and a composition",
			));
		}

		Ok(())
	},

	Message: "every selection has an id and a composition",
}

#[path = "Selection/Defaults_Decl.rs"]
pub mod Defaults_Decl;

#[path = "Selection/Active.rs"]
pub mod Active;

#[path = "Selection/Derive.rs"]
pub mod Derive;

