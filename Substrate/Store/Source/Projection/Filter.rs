//! # LibraryStore::Projection::Filter: row-level security filters declared in the root
//!
//! ## Contract
//!
//! - `Filter` rows `{ ID, Table, Expr }` MUST record one row-level filter;
//!   `Expr` is a conjunction (`&&`) of `Field=Value` and `Field!=Value` terms;
//!   `Allows(Expr, Row)` MUST evaluate against the JSON row.
//! - `For_Table(Store, Table)` MUST return one table's filters ordered by `ID`;
//!   `Scope` MUST be fixed to `Root`.
//! - A filter without id, table or expression MUST be refused at write; a
//!   malformed term MUST be refused by `Allows`, never silently allow a row.
//!
//! ## Limits
//!
//! - Filters belong in the root store; mounted extension filters are not
//!   installed.
//! - Evaluated on the read path for views and subscription output.

Family! {

	Filter,

	Schema: "Land.Knowledge.Filter/dev",

	Table: Tabular::Storage::Table::Model::Schema::Filter::Const,

	Title: "Filters",

	Projection: "filters",

	Key_Mode: Summary,

	Field {
		/// The filter id (`Table/Name`).
		ID: String,

		/// The table the filter applies to.
		Table: String,

		/// The predicate: `Field=Value && Field!=Value`.
		Expr: String,
	},

	Key: |Each: &Type| Each.ID.clone(),

	Defaults: Vec::new(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.ID.is_empty() || Each.Table.is_empty() || Each.Expr.is_empty() {
			return Err(String::from(
				"a filter needs an id, a table and an expression",
			));
		}

		Ok(())
	},

	Message: "every filter names its id, table and predicate",
}

#[path = "Filter/For_Table.rs"]
pub mod For_Table;

#[path = "Filter/Allows.rs"]
pub mod Allows;

#[path = "Filter/Permits.rs"]
pub mod Permits;

