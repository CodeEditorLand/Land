//! # Tabular::Query::Select::Select: Select

use crate::Query::Select::Sort_By::Fn as Sort_By;

/// Filter rows by a predicate and sort by a projected key.
pub fn Fn<T, K:Ord>(
	Rows:Vec<T>,

	Predicate:impl Fn(&T) -> bool,

	Key:impl Fn(&T) -> K,
) -> Vec<T> {
	let mut Out:Vec<T> =
		Rows.into_iter().filter(|Each| Predicate(Each)).collect();

	Sort_By(&mut Out, Key);

	Out
}
