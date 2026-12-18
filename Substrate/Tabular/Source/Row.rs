//! # Row: one table read into owned bytes, then parsed in parallel
//!
//! ## What this is
//!
//! The two steps every `Read` in this crate takes: drain a table's cursor into
//! owned key and value bytes, then turn each row into its record.
//!
//! ## Why it exists
//!
//! A redb cursor is one ordered pass over a read transaction - it cannot be
//! walked from several threads - but the work after it can: every row is a
//! `serde_json` parse of its own bytes, and a table read answers a question
//! about all of its rows at once. Draining first and parsing second is what
//! lets the parse run on the rayon pool without holding the cursor across
//! threads, and the answer keeps the table's order, so a parallel read and a
//! sequential one return the same vector.
//!
//! The split is the kind of work, the same split `Runtime::Pool` makes in
//! Maintain: a wait - a child process, a git call - belongs on the async
//! runtime, and a CPU pass over owned bytes belongs on the rayon pool. This
//! module is the second kind, and the store has nothing of the first.
//!
//! ## What it refuses
//!
//! - A borrowed value across threads: the cursor's slices are copied before the
//!   parse, so no read transaction is held by a worker.
//! - An absent table as a failure: a table nothing has written yet is an empty
//!   answer, not an error.
//! - A reordered answer: the parse keeps the cursor's order, so a caller's sort
//!   is the only thing that decides the order a reader sees.
//!
//! Implementation detail: `Bytes` and `Parse` are the two steps; nothing else
//! here.

use rayon::prelude::*;
use redb::{ReadTransaction, ReadableTable, TableDefinition};

/// Every row of one table: its key and its value, owned.
pub fn Bytes(
	Read:&ReadTransaction,

	At:TableDefinition<'static, &'static str, &'static [u8]>,
) -> Result<Vec<(String, Vec<u8>)>, String> {
	let Opened = match Read.open_table(At) {
		Ok(Opened) => Opened,

		// Nothing has written this table yet, so it holds nothing.
		Err(_) => return Ok(Vec::new()),
	};

	let mut Out:Vec<(String, Vec<u8>)> = Vec::new();

	for Each in Opened.iter().map_err(|Problem| format!("{Problem}"))? {
		let (Key, Bytes) = Each.map_err(|Problem| format!("{Problem}"))?;

		Out.push((Key.value().to_string(), Bytes.value().to_vec()));
	}

	Ok(Out)
}

/// Parse every row on the pool, keeping the table's order.
///
/// `Fault` is the caller's own wording for a row that will not parse, so a
/// store read keeps naming the record it could not read.
pub fn Parse<T, F>(
	Row:Vec<(String, Vec<u8>)>,

	Fault:F,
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
