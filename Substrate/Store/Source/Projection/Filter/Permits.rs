//! # LibraryStore::Projection::Filter::Permits: whether a row passes every filter of `Table` (an empty set allows)

/// Whether a row passes every filter of `Table` (an empty set allows).
pub fn Fn(
	Store: &std::path::Path,

	Table: &str,

	Row: &serde_json::Value,
) -> Result<bool, String> {
	Ok(For_Table::Fn(Store, Table)?
		.iter()
		.all(|Each| Allows::Fn(&Each.Expr, Row)))
}

use super::*;
