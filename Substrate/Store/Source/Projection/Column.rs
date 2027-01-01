//! # LibraryStore::Projection::Column: the typed columns of a declared type
//!
//! ## Contract
//!
//! - `Column` rows `{ Table, Name, Type, Default, AutoInc, Primary, Unique,
//!   Position }` MUST hold one row per property of a declared `Schema` type.
//! - `Derive` MUST read `Schema` rows (interface/type/class) and turn each
//!   property signature into name, type after `:`, default after `=`, and
//!   position.
//! - `Columns` MUST return one table's columns ordered by `Position`; `Indexes`
//!   MUST fold `Primary`/`Unique` columns into index declarations.
//! - A column without a table or name MUST be refused at write; non-property
//!   members and signatures without `:` are skipped.
//!
//! ## Limits
//!
//! - Derived columns only; views, filters, query validation and migration rules
//!   read them.
//! - No second column description.

Family! {

	Column,

	Schema: "Land.Knowledge.Column/dev",

	Table: Tabular::Storage::Table::Model::Schema::Column::Const,

	Title: "Columns",

	Projection: "columns",

	Key_Mode: Summary,

	Field {
		/// The declared type (`Schema.Name`).
		Table: String,

		/// The property name.
		Name: String,

		/// The type text after `:` (trimmed), as written.
		Type: String,

		/// The default text after `=` (trimmed), empty when none.
		Default: String,

		/// `true` when the column auto-increments.
		AutoInc: bool,

		/// `true` when the column is the primary key.
		Primary: bool,

		/// `true` when the column is unique.
		Unique: bool,

		/// Declaration position (0-based).
		Position: u32,
	},

	Key: |Each: &Type| format!("{}/{}", Each.Table, Each.Name),

	Defaults: Vec::new(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.Table.is_empty() || Each.Name.is_empty() {
			return Err(String::from("a column needs a table and a name"));
		}

		Ok(())
	},

	Message: "every column names its table, name, type, default, flags and position",
}

/// One index declaration folded from the columns' `Primary`/`Unique` flags.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Index {
	pub Table: String,

	pub Name: String,

	pub Columns: Vec<String>,

	pub Unique: bool,
}

#[path = "Column/Columns.rs"]
pub mod Columns;

#[path = "Column/Indexes.rs"]
pub mod Indexes;

#[path = "Column/Derive.rs"]
pub mod Derive;
