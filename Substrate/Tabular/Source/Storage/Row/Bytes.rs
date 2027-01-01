//! # Tabular::Storage::Row::Bytes: Bytes

/// Every row of one table: its key and its value, owned.
pub fn Fn(
	Read: &ReadTransaction,

	At: TableDefinition<'static, &'static str, &'static [u8]>,
) -> Result<Vec<(String, Vec<u8>)>, String> {
	let Opened = match Read.open_table(At) {
		Ok(Opened) => Opened,

		// Nothing has written this table yet, so it holds nothing.
		Err(redb::TableError::TableDoesNotExist(_)) => return Ok(Vec::new()),

		Err(Problem) => return Err(format!("{Problem}")),
	};

	let mut Out: Vec<(String, Vec<u8>)> =
		Vec::with_capacity(Opened.len().unwrap_or(0) as usize);

	for Each in S!((Opened.iter()) |> Text)? {
		let (Key, Bytes) = S!((Each) |> Text)?;

		Out.push((Key.value().to_string(), Bytes.value().to_vec()));
	}

	Ok(Out)
}

use rayon::prelude::*;
use redb::{
	ReadTransaction,
	ReadableTable,
	ReadableTableMetadata,
	TableDefinition,
};
