//! # LibraryStore::Projection::Filter::Allows

use super::*;

/// Whether a row passes a filter expression: a conjunction of `Field=Value`
/// and `Field!=Value` terms. A malformed term refuses the row (`false`).
pub fn Fn(Expr:&str, Row:&serde_json::Value) -> bool {
	::Tabular::Query::Filter::Allows::Fn(Expr, Row)
}
