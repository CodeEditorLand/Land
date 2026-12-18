//! # Store::Index: the index declarations folded from column flags
//!
//! ## What this is
//!
//! `Index` rows: `{ Table, Name, Columns, Unique }` - one row per index
//! folded from the `Column` flags (`Primary` -> `Table/Primary`, `Unique` ->
//! `Table/Unique/<Column>`). `Derive(Store)` runs `Column::Indexes` and maps
//! the result to rows; `For_Table(Store, Table)` returns one table's indexes
//! ordered by `Name`.
//!
//! ## Why it exists
//!
//! Views may only use indexed reads, subscription queries need an index on
//! their join columns, and a migration that removes an index is breaking.
//! Those rules need index declarations as facts next to the columns.
//!
//! ## What it refuses
//!
//! - An index without a table, a name or a column: refused at write.

Family! {

	Index,

	Schema: "Land.Knowledge.Index/dev",

	Table: Index,

	Title: "Indexes",

	Projection: "indexes",

	Keys: Summary,

	Fields {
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

/// One table's indexes, ordered by `Name`.
pub fn For_Table(
	Store:&std::path::Path,

	Table:&str,
) -> Result<Vec<Type>, String> {
	let mut Out:Vec<Type> =
		Read(Store)?.into_iter().filter(|Each| Each.Table == Table).collect();

	crate::Family::Sort_By(&mut Out, |Each| Each.Name.clone());

	Ok(Out)
}

/// Derive indexes from the `Column` flags via `Column::Indexes`.
pub fn Derive(Store:&std::path::Path) -> Result<Vec<Type>, String> {
	let mut Out:Vec<Type> = crate::Column::Indexes(Store)?
		.into_iter()
		.map(|Each| {
			Type {
				Table:Each.Table,
				Name:Each.Name,
				Columns:Each.Columns,
				Unique:Each.Unique,
			}
		})
		.collect();

	crate::Family::Sort_By(&mut Out, |Each| Each.Name.clone());

	Ok(Out)
}
