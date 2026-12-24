//! # LibraryStore::Projection::Index: the index declarations folded from column flags
//!
//! ## Contract
//!
//! - `Index` rows `{ Table, Name, Columns, Unique }` MUST record one index
//!   folded from `Column` flags (`Primary` -> `Table/Primary`, `Unique` ->
//!   `Table/Unique/<Column>`).
//! - `Derive(Store)` MUST run `Column::Indexes` and map rows; `For_Table(Store,
//!   Table)` MUST return one table's indexes ordered by `Name`.
//! - An index without a table, name or column MUST be refused at write.
//!
//! ## Limits
//!
//! - Views may only use indexed reads; migrations that remove an index are
//!   breaking.
//! - Derived rows only; `Column` is the authority.

Family! {

	Index,

	Schema: "Land.Knowledge.Index/dev",

	Table: Tabular::Storage::Table::Model::Schema::Index::Const,

	Title: "Indexes",

	Projection: "indexes",

	Key_Mode: Summary,

	Field {
		/// The indexed table.
		Table: String,

		/// The index name (`Table/Primary`, `Table/Unique/<Column>`).
		Name: String,

		/// The indexed columns, in order.
		Columns: Vec<String>,

		/// `true` when the index enforces uniqueness.
		Unique: bool,
	},

	Key: |Each: &Type| Each.Name.clone(),

	Defaults: Vec::new(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.Table.is_empty() || Each.Name.is_empty() || Each.Columns.is_empty() {
			return Err(String::from(
				"an index needs a table, a name and at least one column",
			));
		}

		Ok(())
	},

	Message: "every index names its table, name, columns and uniqueness",
}

#[path = "Index/For_Table.rs"]
pub mod For_Table;

#[path = "Index/Derive.rs"]
pub mod Derive;

