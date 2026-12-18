//! # Store::Filter: row-level security filters declared in the root
//!
//! ## What this is
//!
//! `Filter` rows: `{ Id, Table, Expr }` - one row per row-level filter on a
//! table. `Expr` is a conjunction (`&&`) of `Field=Value` and `Field!=Value`
//! terms; `Allows(Expr, Row)` evaluates them against a row as JSON (each
//! term compares the field's string form). `For_Table(Store, Table)` returns
//! one table's filters ordered by `Id`.
//!
//! ## Why it exists
//!
//! A subscription or view output must be filtered per caller: which rows a
//! consumer may see is a fact, not code hidden in a query. A filter row
//! names its table and predicate, is visible to `Check`, projections and the
//! REPL, and is evaluated on the read path (views and subscription output).
//! Filters belong in the root store: a mounted extension's filters are not
//! installed, so `Scope` is fixed to `Root`.
//!
//! ## What it refuses
//!
//! - A filter without an id, a table or an expression: refused at write.
//! - An expression term that is not `Field=Value` / `Field!=Value`: refused by
//!   `Allows` (a malformed filter never silently allows a row).

Family! {

	Filter,

	Schema: "Land.Knowledge.Filter/dev",

	Table: Filter,

	Title: "Filters",

	Projection: "filters",

	Keys: Summary,

	Fields {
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
	let mut Out:Vec<Type> =
		Read(Store)?.into_iter().filter(|Each| Each.Table == Table).collect();

	crate::Family::Sort_By(&mut Out, |Each| Each.Id.clone());

	Ok(Out)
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
