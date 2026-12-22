//! # Tabular::Row: one table read into owned bytes, then parsed in parallel
//!
//! ## Contract
//!
//! - Every `Read` MUST drain a redb cursor into owned key/value bytes, then
//!   parse each row; the answer MUST keep cursor order; `Digest` MUST hash rows
//!   as sorted `(key, JSON bytes)` pairs.
//! - A borrowed value across threads MUST be refused (copy before parse); an
//!   absent table MUST yield an empty answer, not an error; a reordered answer
//!   MUST be refused.
//!
//! ## Limits
//!
//! - Parse runs on the rayon pool without holding the cursor across threads.
//! - CPU pass over owned bytes; async waits belong on the async runtime.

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
		Err(redb::TableError::TableDoesNotExist(_)) => return Ok(Vec::new()),

		Err(Problem) => return Err(format!("{Problem}")),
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

/// Digest a slice of rows in canonical `(key, JSON bytes)` form.
pub fn Digest<T:serde::Serialize>(
	Rows:&[T],

	Key:impl Fn(&T) -> String,
) -> Result<String, String> {

	Ok(::Kernel::Identity::Digest_Rows({
		let Eliminated:Vec<(String, Vec<u8>)> = Rows
			.iter()
			.map(|Each| {
				let Bytes = serde_json::to_vec(Each)
					.map_err(|Error| Error.to_string())?;

				Ok((Key(Each), Bytes))
			})
			.collect::<Result<Vec<_>, String>>()?;

		Eliminated
	}))
}
