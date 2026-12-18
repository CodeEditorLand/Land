//! # Store::Filter: row-level security filters declared in the root
//!
//! ## Contract
//!
//! - `Filter` rows `{ Id, Table, Expr }` MUST record one row-level filter;
//!   `Expr` is a conjunction (`&&`) of `Field=Value` and `Field!=Value` terms;
//!   `Allows(Expr, Row)` MUST evaluate against the JSON row.
//! - `For_Table(Store, Table)` MUST return one table's filters ordered by `Id`;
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

	Table: Filter,

	Title: "Filters",

	Projection: "filters",

	Key_Mode: Summary,

	Field {
		/// The filter id (`Table/Name`).
		Id: String,

		/// The table the filter applies to.
		Table: String,

		/// The predicate: `Field=Value && Field!=Value`.
		Expr: String,
	},

	Key: |Each: &Type| Each.Id.clone(),

	Defaults: Vec::new(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.Id.is_empty() || Each.Table.is_empty() || Each.Expr.is_empty() {
			return Err(String::from(
				"a filter needs an id, a table and an expression",
			));
		}

		Ok(())
	},

	Message: "every filter names its id, table and predicate",
}

/// One table's filters, ordered by `Id`.
pub fn For_Table(
	Store:&std::path::Path,

	Table:&str,
) -> Result<Vec<Type>, String> {
	Ok(crate::Family::Select(
		Read(Store)?,
		|Each| Each.Table == Table,
		|Each| Each.Id.clone(),
	))
}

/// Whether a row passes a filter expression: a conjunction of `Field=Value`
/// and `Field!=Value` terms. A malformed term refuses the row (`false`).
pub fn Allows(Expr:&str, Row:&serde_json::Value) -> bool {
	for Term in Expr.split("&&") {
		let Term = Term.trim();

		if Term.is_empty() {
			continue;
		}

		let (Field, Expected, Equal) =
			if let Some((Field, Value)) = Term.split_once("!=") {
				(Field.trim(), Value.trim(), false)
			} else if let Some((Field, Value)) = Term.split_once('=') {
				(Field.trim(), Value.trim(), true)
			} else {
				return false;
			};

		if Field.is_empty() || Expected.is_empty() {
			return false;
		}

		let Actual = match Row.get(Field) {
			Some(serde_json::Value::String(Text)) => Text.clone(),

			Some(Other) => Other.to_string(),

			None => return false,
		};

		if (Actual == Expected) != Equal {
			return false;
		}
	}

	true
}

/// Whether a row passes every filter of `Table` (an empty set allows).
pub fn Permits(
	Store:&std::path::Path,

	Table:&str,

	Row:&serde_json::Value,
) -> Result<bool, String> {
	Ok(For_Table(Store, Table)?.iter().all(|Each| Allows(&Each.Expr, Row)))
}
