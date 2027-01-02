//! # LibraryStore::Foundation::Family::Select: filter rows by a predicate and sort by a projected key: the shared body of every `For_*` / `Reading` helper

/// Filter rows by a predicate and sort by a projected key: the shared body of
/// every `For_*` / `Reading` helper.
pub fn Fn<T, K: Ord>(
	Rows: Vec<T>,

	Predicate: impl Fn(&T) -> bool,

	Key: impl Fn(&T) -> K,
) -> Vec<T> {
	Tabular::Query::Select::Select::Fn(Rows, Predicate, Key)
}

use super::*;
