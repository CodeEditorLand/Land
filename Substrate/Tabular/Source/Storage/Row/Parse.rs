//! # Tabular::Storage::Row::Parse: Parse

/// Parse every row on the pool, keeping the table's order.
///
/// `Fault` is the caller's own wording for a row that will not parse, so a
/// store read keeps naming the record it could not read.
pub fn Fn<T, F>(
	Row: Vec<(String, Vec<u8>)>,

	Fault: F,
) -> Result<Vec<T>, String>
where
	T: Send,
	F: Fn(&str, &[u8]) -> Result<T, String> + Sync + Send, {
	// A small table (rails, subscriptions, selections: tens of rows) parses
	// faster inline than through a rayon dispatch.
	if Row.len() < 128 {
		return Row
			.iter()
			.map(|(Key, Bytes)| Fault(Key.as_str(), Bytes.as_slice()))
			.collect();
	}

	Row.into_par_iter().map(|(Key, Bytes)| Fault(&Key, &Bytes)).collect()
}

use rayon::prelude::*;
use redb::{ReadTransaction, ReadableTable, TableDefinition};

use crate::Storage::Row::Bytes::Fn as Bytes;
